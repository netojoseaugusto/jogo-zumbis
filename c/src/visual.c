#include "visual.h"

#define ZOOM_X 1.75f
#define ZOOM_Y 1.225f

#define DIRECOES 16
#define QUADROS 18
#define Q_ATAQUE 8
#define Q_QUEDA 12
#define HEROI (2 * DIRECOES * QUADROS)
#define POCAS (3 * DIRECOES * QUADROS)
#define TOTAL_SPRITES (POCAS + 3 + 5)
#define PALETA_HEROI 4
#define PALETA_ENFEITE 5
#define TOTAL_PALETAS 6

// Distância percorrida em um ciclo de caminhada.
#define CICLO_ZUMBI 40.0f
#define CICLO_HEROI 52.0f
#define DISTANCIA_ATAQUE 34.0f
#define PASSOS_POR_QUADRO_QUEDA 4
#define DURACAO_CADAVER 900
#define PASSOS_SUMINDO 128
// Altura do tiro na tela, acima do ponto no chão.
#define ALTURA_TIRO 37
// Blocos do mapa que sorteiam um enfeite cada, em pixels da tela.
#define ENFEITE_L 192
#define ENFEITE_A 134

#define OPACO 0xFF000000u
#define NENHUM UINT32_MAX

// ---------------------------------------------------------------- arte.bin

#define BYTES_CABECALHO 12u
#define BYTES_PALETAS (TOTAL_PALETAS * 256u * 4u)
#define BYTES_CHAO (CHAO_L * CHAO_A * 3u)
#define BYTES_SPRITES (TOTAL_SPRITES * (uint32_t)sizeof(Sprite))
#define INICIO_LINHAS (BYTES_CABECALHO + BYTES_PALETAS + BYTES_CHAO + BYTES_SPRITES)

_Static_assert(sizeof(Sprite) == 12 && sizeof(Linha) == 8, "formato de arte.bin");
_Static_assert((BYTES_CABECALHO + BYTES_PALETAS + BYTES_CHAO) % 4 == 0, "alinhamento");
_Static_assert(__BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__, "arte.bin é little-endian");

// Confere todos os limites aqui, porque o desenho não os verifica depois.
static bool ler_arte(Arte *arte, const uint8_t *b, uint32_t bytes) {
    if (bytes < INICIO_LINHAS) return false;
    const uint32_t *cabecalho = (const uint32_t *)b;
    if (b[0] != 'A' || b[1] != 'R' || b[2] != 'T' || b[3] != 'E' ||
        cabecalho[1] != TOTAL_PALETAS || cabecalho[2] != TOTAL_SPRITES) {
        return false;
    }
    const uint8_t *chao = b + BYTES_CABECALHO + BYTES_PALETAS;
    const Sprite *sprites = (const Sprite *)(chao + BYTES_CHAO);
    const Linha *linhas = (const Linha *)(b + INICIO_LINHAS);

    const uint32_t resto = bytes - INICIO_LINHAS;
    const Sprite *ultimo = &sprites[TOTAL_SPRITES - 1];
    if (ultimo->altura <= 0 || ultimo->linha > resto / sizeof(Linha)) return false;
    const uint32_t total_linhas = ultimo->linha + (uint32_t)ultimo->altura;
    if (total_linhas > resto / sizeof(Linha)) return false;
    for (uint32_t i = 0; i < TOTAL_SPRITES; i++) {
        const Sprite *s = &sprites[i];
        if (s->altura < 0 || s->linha > total_linhas ||
            (uint32_t)s->altura > total_linhas - s->linha) {
            return false;
        }
    }
    const uint32_t bytes_pixels = resto - total_linhas * (uint32_t)sizeof(Linha);
    const uint32_t total_pixels = bytes_pixels / 2;
    for (uint32_t i = 0; i < total_linhas; i++) {
        if (linhas[i].pixel > total_pixels ||
            linhas[i].quantidade > total_pixels - linhas[i].pixel) {
            return false;
        }
    }
    const Linha *ultima = &linhas[total_linhas - 1];
    if ((ultima->pixel + ultima->quantidade) * 2 != bytes_pixels) return false;

    arte->paletas = cabecalho + BYTES_CABECALHO / 4;
    arte->sprites = sprites;
    arte->linhas = linhas;
    arte->pixels = (const uint8_t *)(linhas + total_linhas);
    for (uint32_t i = 0; i < CHAO_L * CHAO_A; i++) {
        const uint8_t *cor = chao + i * 3;
        arte->chao[i] = OPACO | (uint32_t)cor[2] << 16 | (uint32_t)cor[1] << 8 | cor[0];
    }
    return true;
}

static uint8_t canal_de_luz(float tocha, float forca, float ambiente) {
    return (uint8_t)menor_f((forca * tocha + ambiente) * 128.0f, 255.0f);
}

// Tocha quente em volta do jogador e luar frio no resto.
static void calcular_luz(Visual *v) {
    for (int32_t y = 0; y < ALTURA; y++) {
        for (int32_t x = 0; x < LARGURA; x++) {
            float dx = ((float)x - 480.0f) / 480.0f;
            float dy = ((float)y - 258.0f) / 336.0f;
            float d2 = dx * dx + dy * dy;
            float tocha = 1.0f / (1.0f + d2 * 5.5f);
            tocha = tocha * raiz(tocha);
            uint8_t *luz = v->luz[y * LARGURA + x];
            luz[0] = canal_de_luz(tocha, 1.62f, 0.30f);
            luz[1] = canal_de_luz(tocha, 1.34f, 0.32f);
            luz[2] = canal_de_luz(tocha, 1.02f, 0.42f);
        }
    }
}

bool visual_iniciar(Visual *v, const uint8_t *arquivo, uint32_t bytes) {
    if (!ler_arte(&v->arte, arquivo, bytes)) return false;
    calcular_luz(v);
    visual_reiniciar(v);
    return true;
}

void visual_reiniciar(Visual *v) {
    v->sorteio = pcg32_novo(0);
    v->relogio = 0;
    v->total_corpos = 0;
    v->total_cadaveres = 0;
    v->total_gotas = 0;
    v->heroi = (Corpo){.dir = 4};
    v->heroi_andando = false;
    v->desde_tiro = 1000;
    v->desde_fim = 0;
}

// --------------------------------------------------------------- animações

// Direção de 0 a 15, em sentido horário na tela, a partir da direita.
static uint8_t direcao(float dx, float dy) {
    const float ax = absoluto(dx), ay = absoluto(dy);
    // Tangentes de 11,25, 33,75, 56,25 e 78,75 graus.
    int s = ay < ax * 0.19891237f  ? 0
            : ay < ax * 0.6681786f ? 1
            : ay < ax * 1.4966058f ? 2
            : ay < ax * 5.0273395f ? 3
                                   : 4;
    if (dx < 0.0f) s = 8 - s;
    if (dy < 0.0f) s = (16 - s) & 15;
    return (uint8_t)s;
}

// Gira um passo de `atual` para `alvo` pelo lado mais curto.
static uint8_t girar(uint8_t atual, uint8_t alvo) {
    const int falta = (alvo - atual) & 15;
    if (falta == 0) return atual;
    return (atual + (falta <= 8 ? 1 : 15)) & 15;
}

static Corpo novo_corpo(Visual *v, const Jogo *jogo, const Zumbi *z) {
    const uint32_t sorteado = pcg32_proximo(&v->sorteio);
    return (Corpo){
        .x = z->x,
        .y = z->y,
        .fase = (float)(sorteado >> 8 & 31),
        .dir = direcao(jogo->x - z->x, jogo->y - z->y),
        .tipo = sorteado & 7,
    };
}

// Sorteia um número de 0 a menos de 1.
static float acaso(Visual *v) { return (float)pcg32_ate(&v->sorteio, 256) / 256.0f; }

static void matar(Visual *v, const Jogo *jogo, Corpo c) {
    if (v->total_cadaveres == MAXIMO_CADAVERES) {
        v->total_cadaveres--;
        for (uint32_t i = 0; i < v->total_cadaveres; i++) v->cadaveres[i] = v->cadaveres[i + 1];
    }
    const uint8_t poca = (uint8_t)pcg32_ate(&v->sorteio, 3);
    v->cadaveres[v->total_cadaveres++] = (Cadaver){c.x, c.y, c.dir, c.tipo, poca, 0};
    // O sangue espirra para longe do jogador.
    const float dx = c.x - jogo->x, dy = c.y - jogo->y;
    const float d = maior_f(raiz(dx * dx + dy * dy), 1.0f);
    for (int i = 0; i < GOTAS_POR_MORTE; i++) {
        // Um comando por sorteio: numa lista de valores iniciais, C não garante a
        // ordem das chamadas.
        Gota g = {.x = c.x, .y = c.y};
        g.z = 18.0f + 14.0f * acaso(v);
        g.vx = dx / d * 1.5f + acaso(v) * 2.4f - 1.2f;
        g.vy = dy / d * 1.5f + acaso(v) * 2.4f - 1.2f;
        g.vz = acaso(v) * 3.0f;
        v->gotas[v->total_gotas++] = g;
    }
}

// Repete na lista de corpos as mesmas entradas e saídas da simulação.
static void acompanhar_lista(Visual *v, const Jogo *jogo) {
    const uint32_t retirados = jogo->modo == MODO_JOGO ? jogo->total_mortos : 0;
    // Os novos entram no fim, antes da retirada dos mortos. Quem é novo nasce
    // longe dos tiros, então nunca morre no mesmo passo.
    while (v->total_corpos < jogo->total_zumbis + retirados) {
        const Zumbi *z = &jogo->zumbis[v->total_corpos - retirados];
        v->corpos[v->total_corpos++] = novo_corpo(v, jogo, z);
    }
    for (uint32_t k = 0; k < jogo->total_mortos; k++) matar(v, jogo, v->corpos[jogo->mortos[k]]);

    if (jogo->modo == MODO_TESTE) {
        for (uint32_t k = 0; k < jogo->total_mortos; k++) {
            const uint32_t i = jogo->mortos[k];
            v->corpos[i] = novo_corpo(v, jogo, &jogo->zumbis[i]);
        }
        return;
    }
    if (retirados == 0) return;
    uint32_t k = 0, mantidos = 0;
    for (uint32_t i = 0; i < v->total_corpos; i++) {
        if (k < retirados && jogo->mortos[k] == i) {
            k++;
        } else {
            v->corpos[mantidos++] = v->corpos[i];
        }
    }
    v->total_corpos = mantidos;
}

static void animar_heroi(Visual *v, const Jogo *jogo) {
    Corpo *h = &v->heroi;
    if (jogo->fim) {
        v->desde_fim++;
        return;
    }
    const float dx = jogo->x - h->x, dy = jogo->y - h->y;
    v->heroi_andando = dx != 0.0f || dy != 0.0f;
    v->desde_tiro++;
    if (jogo->recarga == PASSOS_RECARGA) v->desde_tiro = 0;
    // Mira no alvo enquanto atira; sem alvo, olha para onde anda.
    if (v->desde_tiro < 30) {
        h->dir = girar(h->dir, direcao(jogo->mira.x, jogo->mira.y));
    } else if (v->heroi_andando) {
        h->dir = girar(h->dir, direcao(dx, dy));
    }
    if (v->heroi_andando) {
        // Andar de costas para a mira inverte a caminhada.
        const int falta = (direcao(dx, dy) - h->dir) & 15;
        const float avanco = raiz(dx * dx + dy * dy);
        h->fase += falta >= 5 && falta <= 11 ? CICLO_HEROI - avanco : avanco;
        if (h->fase >= CICLO_HEROI) h->fase -= CICLO_HEROI;
    }
    h->x = jogo->x;
    h->y = jogo->y;
}

void visual_animar(Visual *v, const Jogo *jogo) {
    v->relogio++;
    acompanhar_lista(v, jogo);

    for (uint32_t i = 0; i < v->total_corpos; i++) {
        Corpo *c = &v->corpos[i];
        const Zumbi *z = &jogo->zumbis[i];
        if ((v->relogio + i) % 3 == 0) {
            c->dir = girar(c->dir, direcao(jogo->x - z->x, jogo->y - z->y));
        }
        // As pernas acompanham o quanto ele realmente se moveu.
        c->fase += maior_f(absoluto(z->x - c->x), absoluto(z->y - c->y));
        if (c->fase >= CICLO_ZUMBI) c->fase -= CICLO_ZUMBI;
        c->x = z->x;
        c->y = z->y;
    }

    uint32_t mantidos = 0;
    for (uint32_t i = 0; i < v->total_cadaveres; i++) {
        Cadaver c = v->cadaveres[i];
        c.idade++;
        if (c.idade < DURACAO_CADAVER) v->cadaveres[mantidos++] = c;
    }
    v->total_cadaveres = mantidos;

    mantidos = 0;
    for (uint32_t i = 0; i < v->total_gotas; i++) {
        Gota g = v->gotas[i];
        g.x += g.vx;
        g.y += g.vy;
        g.z += g.vz;
        g.vz -= 0.25f;
        if (g.z > 0.0f) v->gotas[mantidos++] = g;
    }
    v->total_gotas = mantidos;

    animar_heroi(v, jogo);
}

// ----------------------------------------------------------------- desenho

typedef struct {
    int32_t x, y;
} Pixel;

// Ponto da tela em que fica uma posição do mapa.
static Pixel na_tela(Pixel camera, float x, float y) {
    return (Pixel){piso(x * ZOOM_X) - camera.x, piso(y * ZOOM_Y) - camera.y};
}

// `a` vai de 0 (só fundo) a 256 (só cor). Mistura vermelho e azul juntos.
static uint32_t misturar(uint32_t fundo, uint32_t cor, uint32_t a) {
    const uint32_t n = 256 - a;
    const uint32_t rb = ((fundo & 0xFF00FF) * n + (cor & 0xFF00FF) * a) >> 8 & 0xFF00FF;
    const uint32_t g = ((fundo >> 8 & 255) * n + (cor >> 8 & 255) * a) & 0xFF00;
    return OPACO | rb | g;
}

static uint32_t somar(uint32_t p, uint32_t r, uint32_t g, uint32_t b) {
    r = menor_u((p & 255) + r, 255);
    g = menor_u((p >> 8 & 255) + g, 255);
    b = menor_u((p >> 16 & 255) + b, 255);
    return OPACO | b << 16 | g << 8 | r;
}

static void desenhar_linha(uint32_t *restrict destino, const uint8_t *restrict origem,
                           int32_t quantidade, const uint32_t *restrict cores,
                           uint32_t opacidade) {
    for (int32_t i = 0; i < quantidade; i++) {
        uint32_t a = origem[2 * i + 1];
        if (a == 0) continue;
        // 0..255 vira 0..256 para que opaco cubra por completo.
        a = (a + (a >> 7)) * opacidade >> 8;
        destino[i] = misturar(destino[i], cores[origem[2 * i]], a);
    }
}

// Copia um sprite com o ponto de apoio em `p`. `opacidade` vai de 0 a 256.
static void desenhar_sprite(const Arte *arte, uint32_t *buffer, uint32_t qual, uint32_t paleta,
                            Pixel p, uint32_t opacidade) {
    const Sprite *s = &arte->sprites[qual];
    const uint32_t *cores = arte->paletas + paleta * 256;
    const int32_t esquerda = p.x + s->ox, topo = p.y + s->oy;
    if (esquerda >= LARGURA || esquerda + s->largura <= 0) return;
    const int32_t y0 = maior(topo, 0), y1 = menor(topo + s->altura, ALTURA);
    for (int32_t y = y0; y < y1; y++) {
        const Linha *l = &arte->linhas[s->linha + (uint32_t)(y - topo)];
        const int32_t inicio = esquerda + l->x;
        const int32_t x0 = maior(inicio, 0), x1 = menor(inicio + l->quantidade, LARGURA);
        if (x0 >= x1) continue;
        const uint8_t *origem = arte->pixels + (l->pixel + (uint32_t)(x0 - inicio)) * 2;
        desenhar_linha(buffer + y * LARGURA + x0, origem, x1 - x0, cores, opacidade);
    }
}

static void sprite_zumbi(const Arte *arte, uint32_t *buffer, uint8_t tipo, uint8_t dir,
                         uint32_t quadro, Pixel p, uint32_t opacidade) {
    const uint32_t modelo = tipo & 1;
    const uint32_t sprite = (modelo * DIRECOES + dir) * QUADROS + quadro;
    desenhar_sprite(arte, buffer, sprite, tipo >> 1, p, opacidade);
}

// Divisão que arredonda para baixo também com negativos. `b` é positivo.
static int32_t dividir_piso(int32_t a, int32_t b) { return a / b - (a % b < 0); }

static void desenhar_chao(const Arte *arte, uint32_t *buffer, Pixel camera) {
    const int32_t inicio = camera.x & (CHAO_L - 1);
    const int32_t primeira = menor(LARGURA, CHAO_L - inicio);
    for (int32_t y = 0; y < ALTURA; y++) {
        uint32_t *linha = buffer + y * LARGURA;
        const uint32_t *origem = arte->chao + ((y + camera.y) & (CHAO_A - 1)) * CHAO_L;
        __builtin_memcpy(linha, origem + inicio, (uint32_t)primeira * 4);
        __builtin_memcpy(linha + primeira, origem, (uint32_t)(LARGURA - primeira) * 4);
    }
    // Enfeites espalhados: cada bloco do mapa sorteia o seu, sempre igual.
    const int32_t cx0 = dividir_piso(camera.x - 40, ENFEITE_L);
    const int32_t cx1 = dividir_piso(camera.x + LARGURA + 40, ENFEITE_L);
    const int32_t cy0 = dividir_piso(camera.y - 40, ENFEITE_A);
    const int32_t cy1 = dividir_piso(camera.y + ALTURA + 40, ENFEITE_A);
    for (int32_t cy = cy0; cy <= cy1; cy++) {
        for (int32_t cx = cx0; cx <= cx1; cx++) {
            uint32_t h = (uint32_t)cx * 0x9E3779B1u ^ (uint32_t)cy * 0x85EBCA77u;
            h = (h ^ h >> 15) * 0x2C1B3C6Du;
            h ^= h >> 13;
            const uint32_t tipo = h & 15;
            if (tipo >= 8) continue;
            const Pixel p = {cx * ENFEITE_L + (int32_t)(h >> 8 & 127) - camera.x,
                             cy * ENFEITE_A + (int32_t)(h >> 16 & 127) - camera.y};
            desenhar_sprite(arte, buffer, POCAS + tipo, PALETA_ENFEITE, p, tipo < 3 ? 150 : 256);
        }
    }
}

// Opacidade de um cadáver, que some aos poucos no fim da sua duração.
static uint32_t opacidade_cadaver(const Cadaver *c) {
    return menor_u((DURACAO_CADAVER - c->idade) * 256 / PASSOS_SUMINDO, 256);
}

static void desenhar_cadaveres(const Visual *v, uint32_t *buffer, Pixel camera) {
    for (uint32_t i = 0; i < v->total_cadaveres; i++) {
        const Cadaver *c = &v->cadaveres[i];
        // A poça cresce em opacidade enquanto o corpo cai.
        const uint32_t surge = menor_u(c->idade * 8, 256);
        desenhar_sprite(&v->arte, buffer, POCAS + c->poca, PALETA_ENFEITE,
                        na_tela(camera, c->x, c->y), opacidade_cadaver(c) * surge >> 8);
    }
    for (uint32_t i = 0; i < v->total_cadaveres; i++) {
        const Cadaver *c = &v->cadaveres[i];
        const uint32_t quadro = Q_QUEDA + menor_u(c->idade / PASSOS_POR_QUADRO_QUEDA, 5);
        sprite_zumbi(&v->arte, buffer, c->tipo, c->dir, quadro, na_tela(camera, c->x, c->y),
                     opacidade_cadaver(c));
    }
}

static void desenhar_heroi(const Visual *v, const Jogo *jogo, uint32_t *buffer,
                           uint32_t opacidade) {
    uint32_t quadro;
    if (jogo->fim) {
        quadro = Q_QUEDA + menor_u(v->desde_fim / 6, 5);
    } else if (v->heroi_andando) {
        quadro = (uint32_t)(v->heroi.fase * (8.0f / CICLO_HEROI)) & 7;
    } else {
        quadro = Q_ATAQUE + menor_u(v->desde_tiro / 3, 2);
    }
    const Pixel centro = {LARGURA / 2, ALTURA / 2};
    desenhar_sprite(&v->arte, buffer, HEROI + v->heroi.dir * QUADROS + quadro, PALETA_HEROI,
                    centro, opacidade);
}

static void desenhar_zumbi(const Visual *v, const Jogo *jogo, uint32_t *buffer, Pixel camera,
                           const Corpo *c) {
    const float dx = c->x - jogo->x, dy = c->y - jogo->y;
    uint32_t quadro;
    if (dx * dx + dy * dy < DISTANCIA_ATAQUE * DISTANCIA_ATAQUE) {
        quadro = Q_ATAQUE + (v->relogio / 8 + c->tipo) % 4;
    } else {
        quadro = (uint32_t)(c->fase * (8.0f / CICLO_ZUMBI)) & 7;
    }
    sprite_zumbi(&v->arte, buffer, c->tipo, c->dir, quadro, na_tela(camera, c->x, c->y), 256);
}

// Desenha de cima para baixo na tela, para que os da frente cubram os outros.
static void desenhar_personagens(Visual *v, const Jogo *jogo, uint32_t *buffer, Pixel camera) {
    for (uint32_t linha = 0; linha < LINHAS_ORDENADAS; linha++) v->primeiro[linha] = NENHUM;
    // Do último para o primeiro: cada linha fica em ordem crescente de índice.
    // O herói entra por último e fica atrás dos zumbis da mesma linha.
    const uint32_t heroi = v->total_corpos;
    for (uint32_t i = heroi; i-- > 0;) {
        const Pixel p = na_tela(camera, v->corpos[i].x, v->corpos[i].y);
        if (p.x > -FOLGA && p.x < LARGURA + FOLGA && p.y >= -FOLGA && p.y < ALTURA + FOLGA) {
            v->proximo[i] = v->primeiro[p.y + FOLGA];
            v->primeiro[p.y + FOLGA] = i;
        }
    }
    v->proximo[heroi] = v->primeiro[ALTURA / 2 + FOLGA];
    v->primeiro[ALTURA / 2 + FOLGA] = heroi;

    for (uint32_t linha = 0; linha < LINHAS_ORDENADAS; linha++) {
        for (uint32_t i = v->primeiro[linha]; i != NENHUM; i = v->proximo[i]) {
            if (i == heroi) {
                desenhar_heroi(v, jogo, buffer, 256);
            } else {
                desenhar_zumbi(v, jogo, buffer, camera, &v->corpos[i]);
            }
        }
    }
}

static void desenhar_gota(uint32_t *buffer, Pixel p) {
    for (int32_t y = maior(p.y, 0); y < menor(p.y + 2, ALTURA); y++) {
        for (int32_t x = maior(p.x, 0); x < menor(p.x + 2, LARGURA); x++) {
            buffer[y * LARGURA + x] = 0xFF101078u;
        }
    }
}

static void aplicar_luz(uint32_t *restrict buffer, const uint8_t (*restrict luz)[4],
                        uint32_t frio) {
    for (uint32_t i = 0; i < LARGURA * ALTURA; i++) {
        const uint32_t p = buffer[i];
        const uint32_t r = menor_u((p & 255) * luz[i][0] >> 7, 255);
        const uint32_t g = menor_u((p >> 8 & 255) * luz[i][1] * frio >> 14, 255);
        const uint32_t b = menor_u((p >> 16 & 255) * luz[i][2] * frio >> 14, 255);
        buffer[i] = OPACO | b << 16 | g << 8 | r;
    }
}

// Força de uma elipse no pixel a (dx, dy) do centro: 256 no centro, 0 fora dela.
static inline uint32_t forca_elipse(int32_t dx, int32_t dy, int32_t rx, int32_t ry) {
    dx = dx * 256 / rx;
    dy = dy * 256 / ry;
    const int32_t d2 = (dx * dx + dy * dy) >> 8;
    return d2 < 256 ? (uint32_t)(256 - d2) : 0;
}

// O tiro ilumina o que está perto dele: realça as cores que já existem ali.
static void clarao(uint32_t *buffer, Pixel c) {
    const int32_t rx = 80, ry = 56;
    for (int32_t y = maior(c.y - ry, 0); y < menor(c.y + ry + 1, ALTURA); y++) {
        for (int32_t x = maior(c.x - rx, 0); x < menor(c.x + rx + 1, LARGURA); x++) {
            uint32_t f = forca_elipse(x - c.x, y - c.y, rx, ry);
            if (f == 0) continue;
            f = f * f >> 8;
            uint32_t *p = &buffer[y * LARGURA + x];
            const uint32_t r = *p & 255, g = *p >> 8 & 255, b = *p >> 16 & 255;
            *p = somar(*p, (r * 2 + 10) * f >> 8, (g * 5 / 4 + 4) * f >> 8, b * f >> 10);
        }
    }
}

static void brilho(uint32_t *buffer, Pixel c, int32_t raio, uint32_t forca) {
    for (int32_t y = maior(c.y - raio, 0); y < menor(c.y + raio + 1, ALTURA); y++) {
        for (int32_t x = maior(c.x - raio, 0); x < menor(c.x + raio + 1, LARGURA); x++) {
            uint32_t f = forca_elipse(x - c.x, y - c.y, raio, raio);
            if (f == 0) continue;
            f = (f * f >> 8) * forca >> 8;
            uint32_t *p = &buffer[y * LARGURA + x];
            *p = somar(*p, f, f * 5 / 8, f * f >> 10);
        }
    }
}

static void desenhar_tiro(uint32_t *buffer, Pixel camera, const Tiro *t) {
    const Pixel p = na_tela(camera, t->x, t->y);
    clarao(buffer, p);
    // Rastro: pontos de luz cada vez mais fracos atrás do virote.
    for (int32_t k = 0; k < 12; k++) {
        const float atras = (float)k * 1.6f;
        const Pixel ponto = {p.x - (int32_t)(t->vx * 0.1f * atras * ZOOM_X),
                             p.y - ALTURA_TIRO - (int32_t)(t->vy * 0.1f * atras * ZOOM_Y)};
        brilho(buffer, ponto, k == 0 ? 9 : 6, (uint32_t)(190 - 15 * k));
    }
}

// Globo no canto da tela, cheio na proporção da vida.
static void globo_de_vida(uint32_t *buffer, int32_t vida, uint32_t relogio) {
    const int32_t cx = 64, cy = 474, raio = 46;
    const int32_t nivel = cy + 40 - 80 * maior(vida, 0) / VIDA_INICIAL;
    for (int32_t y = cy - raio; y <= cy + raio; y++) {
        for (int32_t x = cx - raio; x <= cx + raio; x++) {
            const int32_t dx = x - cx, dy = y - cy;
            const int32_t d2 = dx * dx + dy * dy;
            if (d2 > raio * raio) continue;
            uint32_t *p = &buffer[y * LARGURA + x];
            if (d2 > 40 * 40) {
                // Aro de metal, claro em cima à esquerda.
                const uint32_t v = (uint32_t)menor(maior(74 - (dx + dy) * 3 / 4, 18), 150);
                *p = OPACO | (v * 5 / 8) << 16 | (v * 3 / 4) << 8 | v;
                continue;
            }
            // Superfície do líquido com uma ondulação triangular.
            const int32_t t = (x + (int32_t)(relogio / 4)) & 15;
            const int32_t onda = (t < 8 ? t : 15 - t) / 3;
            const uint32_t e = (uint32_t)(1600 - d2);
            const int32_t dbx = dx + 14, dby = dy + 16;
            const uint32_t reflexo = (uint32_t)maior(260 - dbx * dbx - dby * dby, 0) / 3;
            const uint32_t cor = y + onda >= nivel
                ? (6 + e / 90) << 16 | (4 + e / 110) << 8 | (60 + e / 11)
                : (12 + e / 140) << 16 | (10 + e / 160) << 8 | (14 + e / 110);
            *p = somar(cor, reflexo, reflexo, reflexo);
        }
    }
}

void visual_desenhar(Visual *v, const Jogo *jogo, uint32_t *buffer) {
    const Pixel camera = {piso(jogo->x * ZOOM_X) - LARGURA / 2, piso(jogo->y * ZOOM_Y) - ALTURA / 2};

    desenhar_chao(&v->arte, buffer, camera);
    desenhar_cadaveres(v, buffer, camera);
    desenhar_personagens(v, jogo, buffer, camera);
    // Reaparece translúcido por cima de todos, para não sumir na multidão.
    desenhar_heroi(v, jogo, buffer, 120);
    for (uint32_t i = 0; i < v->total_gotas; i++) {
        const Gota *g = &v->gotas[i];
        Pixel p = na_tela(camera, g->x, g->y);
        p.y -= (int32_t)(g->z * 1.25f);
        desenhar_gota(buffer, p);
    }
    // Nos primeiros instantes depois de um golpe, a cena fica avermelhada.
    const bool ferido = jogo->modo == MODO_JOGO && (jogo->invulneravel > 22 || jogo->fim);
    aplicar_luz(buffer, v->luz, ferido ? 100 : 128);
    for (uint32_t i = 0; i < jogo->total_tiros; i++) desenhar_tiro(buffer, camera, &jogo->tiros[i]);
    if (jogo->modo == MODO_JOGO) globo_de_vida(buffer, jogo->vida, v->relogio);
}
