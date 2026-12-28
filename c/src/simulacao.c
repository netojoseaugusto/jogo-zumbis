#include "simulacao.h"

// Sorteia pontos inteiros num quadrado até um deles cair no anel em volta do
// jogador. Dispensa seno e cosseno.
static Zumbi sortear_zumbi(Jogo *jogo) {
    const int32_t min = jogo->raio_min, max = jogo->raio_max;
    const uint32_t lado = (uint32_t)(2 * max + 1);
    for (;;) {
        int32_t dx = (int32_t)pcg32_ate(&jogo->sorteio, lado) - max;
        int32_t dy = (int32_t)pcg32_ate(&jogo->sorteio, lado) - max;
        int32_t d2 = dx * dx + dy * dy;
        if (d2 >= min * min && d2 <= max * max) {
            return (Zumbi){jogo->x + (float)dx, jogo->y + (float)dy, false};
        }
    }
}

// Raiz quadrada arredondada para baixo. Só é usada ao iniciar.
static int32_t raiz_inteira(uint32_t v) {
    uint32_t r = 0;
    while ((r + 1) * (r + 1) <= v) r++;
    return (int32_t)r;
}

void jogo_iniciar(Jogo *jogo, uint32_t semente, Modo modo, uint32_t quantidade) {
    if (quantidade < 1) quantidade = 1;
    if (quantidade > MAXIMO_ZUMBIS_TESTE) quantidade = MAXIMO_ZUMBIS_TESTE;

    jogo->modo = modo;
    jogo->passos = 0;
    jogo->fim = false;
    jogo->vida = VIDA_INICIAL;
    jogo->pontos = 0;
    jogo->recarga = 0;
    jogo->invulneravel = 0;
    jogo->x = 0.0f;
    jogo->y = 0.0f;
    jogo->sorteio = pcg32_novo(semente);
    jogo->total_zumbis = 0;
    jogo->total_tiros = 0;
    jogo->total_mortos = 0;
    jogo->mira = (Ponto){0.0f, 1.0f};
    if (modo == MODO_JOGO) {
        jogo->raio_min = RAIO_MIN_JOGO;
        jogo->raio_max = RAIO_MAX_JOGO;
        return;
    }
    // A área cresce com a quantidade, mantendo a densidade inicial.
    jogo->raio_min = RAIO_MIN_TESTE;
    jogo->raio_max = RAIO_MIN_TESTE + raiz_inteira(quantidade * 200);
    for (uint32_t i = 0; i < quantidade; i++) jogo->zumbis[i] = sortear_zumbi(jogo);
    jogo->total_zumbis = quantidade;
}

uint32_t jogo_onda(const Jogo *jogo) { return 1 + jogo->passos / PASSOS_POR_ONDA; }

static float ligado(uint32_t entrada, uint32_t bit) { return entrada & bit ? 1.0f : 0.0f; }

static void mover_jogador(Jogo *jogo, uint32_t entrada) {
    float dx = ligado(entrada, DIREITA) - ligado(entrada, ESQUERDA);
    float dy = ligado(entrada, BAIXO) - ligado(entrada, CIMA);
    float passo = VELOCIDADE_JOGADOR;
    if (dx != 0.0f && dy != 0.0f) passo *= DIAGONAL;
    jogo->x += dx * passo;
    jogo->y += dy * passo;
}

static void criar_onda(Jogo *jogo) {
    if (jogo->modo == MODO_TESTE || jogo->passos % PASSOS_ENTRE_GRUPOS != 0) return;
    const uint32_t onda = jogo_onda(jogo);
    for (uint32_t i = 0; i < onda && jogo->total_zumbis < MAXIMO_ZUMBIS_JOGO; i++) {
        jogo->zumbis[jogo->total_zumbis++] = sortear_zumbi(jogo);
    }
}

static void atirar(Jogo *jogo) {
    if (jogo->recarga > 0) jogo->recarga--;
    if (jogo->recarga > 0) return;
    int32_t alvo = mais_proximo(&jogo->grade, jogo->zumbis, jogo->x, jogo->y, ALCANCE_ARMA);
    if (alvo == NENHUM_ZUMBI) return;

    float dx = jogo->zumbis[alvo].x - jogo->x;
    float dy = jogo->zumbis[alvo].y - jogo->y;
    float d2 = dx * dx + dy * dy;
    float vx = VELOCIDADE_TIRO, vy = 0.0f;
    if (d2 > 0.0f) {
        float d = raiz(d2);
        vx = dx / d * VELOCIDADE_TIRO;
        vy = dy / d * VELOCIDADE_TIRO;
    }
    jogo->tiros[jogo->total_tiros++] = (Tiro){jogo->x, jogo->y, vx, vy, PASSOS_TIRO};
    jogo->mira = (Ponto){vx, vy};
    jogo->recarga = PASSOS_RECARGA;
}

static void mover_tiros(Jogo *jogo) {
    uint32_t mantidos = 0;
    for (uint32_t i = 0; i < jogo->total_tiros; i++) {
        Tiro t = jogo->tiros[i];
        t.x += t.vx;
        t.y += t.vy;
        t.passos--;
        int32_t alvo = mais_proximo(&jogo->grade, jogo->zumbis, t.x, t.y, DISTANCIA_ACERTO);
        if (alvo != NENHUM_ZUMBI) {
            jogo->zumbis[alvo].morto = true;
            jogo->pontos += PONTOS_POR_ZUMBI;
        } else if (t.passos > 0) {
            jogo->tiros[mantidos++] = t;
        }
    }
    jogo->total_tiros = mantidos;
}

static void causar_dano(Jogo *jogo) {
    if (jogo->invulneravel > 0) jogo->invulneravel--;
    if (jogo->invulneravel > 0) return;
    if (mais_proximo(&jogo->grade, jogo->zumbis, jogo->x, jogo->y, DISTANCIA_CONTATO) ==
        NENHUM_ZUMBI) {
        return;
    }
    jogo->invulneravel = PASSOS_INVULNERAVEL;
    if (jogo->modo == MODO_JOGO) {
        jogo->vida -= DANO_CONTATO;
        jogo->fim = jogo->vida <= 0;
    }
}

static float limitar_empurrao(float v) {
    return menor_f(maior_f(v, -EMPURRAO_MAXIMO), EMPURRAO_MAXIMO);
}

Vizinhos examinar_vizinhos(const Grade *grade, const Zumbi *zumbis, uint32_t i,
                           float alvo_x, float alvo_y) {
    const float x = zumbis[i].x, y = zumbis[i].y;
    const int32_t cx = celula(x), cy = celula(y);
    float ex = 0.0f, ey = 0.0f;
    bool bloqueado = false;
    for (int32_t gy = cy - 1; gy <= cy + 1; gy++) {
        for (int32_t gx = cx - 1; gx <= cx + 1; gx++) {
            Itens itens = itens_da_celula(grade, gx, gy);
            for (const uint32_t *item = itens.inicio; item < itens.fim; item++) {
                uint32_t j = *item;
                if (j == i) continue;
                float dx = x - zumbis[j].x;
                float dy = y - zumbis[j].y;
                float d2 = dx * dx + dy * dy;
                if (d2 >= DIAMETRO_ZUMBI * DIAMETRO_ZUMBI) continue;
                // (dx, dy) aponta do vizinho para `i`: produto negativo = à frente.
                if (d2 < DISTANCIA_BLOQUEIO * DISTANCIA_BLOQUEIO &&
                    dx * alvo_x + dy * alvo_y < 0.0f) {
                    bloqueado = true;
                }
                if (d2 > 0.0f) {
                    float d = raiz(d2);
                    float f = (DIAMETRO_ZUMBI - d) * FORCA_EMPURRAO / d;
                    ex += dx * f;
                    ey += dy * f;
                } else if (i < j) {
                    // Mesma posição: o de menor índice vai para a esquerda.
                    ex -= DIAMETRO_ZUMBI * FORCA_EMPURRAO;
                } else {
                    ex += DIAMETRO_ZUMBI * FORCA_EMPURRAO;
                }
            }
        }
    }
    return (Vizinhos){limitar_empurrao(ex), limitar_empurrao(ey), bloqueado};
}

// Todos leem as posições do início da fase; as novas entram só no final.
static void mover_zumbis(Jogo *jogo) {
    const uint32_t total = jogo->total_zumbis;
    for (uint32_t i = 0; i < total; i++) {
        const Zumbi *z = &jogo->zumbis[i];
        float dx = jogo->x - z->x;
        float dy = jogo->y - z->y;
        float d2 = dx * dx + dy * dy;
        Vizinhos v = examinar_vizinhos(&jogo->grade, jogo->zumbis, i, dx, dy);
        float nx = z->x + v.ex;
        float ny = z->y + v.ey;
        if (!v.bloqueado && d2 >= DISTANCIA_PARADA * DISTANCIA_PARADA) {
            float d = raiz(d2);
            nx += dx / d * VELOCIDADE_ZUMBI;
            ny += dy / d * VELOCIDADE_ZUMBI;
        }
        jogo->novas[i] = (Ponto){nx, ny};
    }
    for (uint32_t i = 0; i < total; i++) {
        jogo->zumbis[i].x = jogo->novas[i].x;
        jogo->zumbis[i].y = jogo->novas[i].y;
    }
}

static void retirar_mortos(Jogo *jogo) {
    for (uint32_t i = 0; i < jogo->total_zumbis; i++) {
        if (jogo->zumbis[i].morto) jogo->mortos[jogo->total_mortos++] = i;
    }
    if (jogo->total_mortos == 0) return;
    if (jogo->modo == MODO_TESTE) {
        for (uint32_t k = 0; k < jogo->total_mortos; k++) {
            jogo->zumbis[jogo->mortos[k]] = sortear_zumbi(jogo);
        }
        return;
    }
    uint32_t mantidos = 0;
    for (uint32_t i = 0; i < jogo->total_zumbis; i++) {
        if (!jogo->zumbis[i].morto) jogo->zumbis[mantidos++] = jogo->zumbis[i];
    }
    jogo->total_zumbis = mantidos;
}

// A ordem das fases faz parte da especificação.
void jogo_atualizar(Jogo *jogo, uint32_t entrada) {
    jogo->total_mortos = 0;
    if (jogo->fim) return;
    mover_jogador(jogo, entrada);
    criar_onda(jogo);
    grade_montar(&jogo->grade, jogo->zumbis, jogo->total_zumbis);
    atirar(jogo);
    mover_tiros(jogo);
    causar_dano(jogo);
    mover_zumbis(jogo);
    retirar_mortos(jogo);
    jogo->passos++;
}

static uint32_t fnv_u32(uint32_t h, uint32_t v) {
    for (int byte = 0; byte < 4; byte++) {
        h = (h ^ (v >> (8 * byte) & 255)) * 16777619u;
    }
    return h;
}

static uint32_t fnv_f32(uint32_t h, float v) {
    union { float f; uint32_t bits; } u = {.f = v};
    return fnv_u32(h, u.bits);
}

uint32_t jogo_hash(const Jogo *jogo) {
    uint32_t h = 2166136261u;
    h = fnv_u32(h, jogo->passos);
    h = fnv_u32(h, jogo->fim);
    h = fnv_u32(h, (uint32_t)jogo->vida);
    h = fnv_u32(h, jogo->pontos);
    h = fnv_u32(h, jogo->recarga);
    h = fnv_u32(h, jogo->invulneravel);
    h = fnv_f32(h, jogo->x);
    h = fnv_f32(h, jogo->y);
    h = fnv_u32(h, (uint32_t)jogo->sorteio.estado);
    h = fnv_u32(h, (uint32_t)(jogo->sorteio.estado >> 32));
    h = fnv_u32(h, jogo->total_zumbis);
    for (uint32_t i = 0; i < jogo->total_zumbis; i++) {
        h = fnv_f32(h, jogo->zumbis[i].x);
        h = fnv_f32(h, jogo->zumbis[i].y);
    }
    h = fnv_u32(h, jogo->total_tiros);
    for (uint32_t i = 0; i < jogo->total_tiros; i++) {
        const Tiro *t = &jogo->tiros[i];
        h = fnv_f32(h, t->x);
        h = fnv_f32(h, t->y);
        h = fnv_f32(h, t->vx);
        h = fnv_f32(h, t->vy);
        h = fnv_u32(h, t->passos);
    }
    return h;
}
