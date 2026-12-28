// Testes nativos, os mesmos da versão em Rust. Rode com c/testar.sh, que liga os
// verificadores de memória e de comportamento indefinido.
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../src/aleatorio.h"
#include "../src/desenho.h"
#include "../src/grade.h"
#include "../src/simulacao.h"
#include "../src/visual.h"

#define CONFERIR(condicao, ...)                                  \
    do {                                                         \
        if (!(condicao)) {                                       \
            fprintf(stderr, "%s:%d: ", __FILE__, __LINE__);      \
            fprintf(stderr, __VA_ARGS__);                        \
            fputc('\n', stderr);                                 \
            exit(1);                                             \
        }                                                        \
    } while (0)

#define TOTAL_ENTRADAS 3900

static uint8_t *entradas, *arte;
static uint32_t bytes_arte;
static Jogo jogo, outro;
static Visual visual;
static Grade grade;
static uint32_t buffer[LARGURA * ALTURA];

static uint8_t *ler_arquivo(const char *nome, uint32_t *bytes) {
    FILE *f = fopen(nome, "rb");
    CONFERIR(f, "não abriu %s", nome);
    fseek(f, 0, SEEK_END);
    *bytes = (uint32_t)ftell(f);
    rewind(f);
    uint8_t *conteudo = malloc(*bytes);
    CONFERIR(conteudo && fread(conteudo, 1, *bytes, f) == *bytes, "não leu %s", nome);
    fclose(f);
    return conteudo;
}

static uint32_t hash_do_buffer(void) {
    const uint8_t *b = (const uint8_t *)buffer;
    uint32_t h = 2166136261u;
    for (size_t i = 0; i < sizeof buffer; i++) h = (h ^ b[i]) * 16777619u;
    return h;
}

static void pcg32_confere_com_a_referencia_oficial(void) {
    const uint32_t esperado[] = {0xa15c02b7, 0x7b47f409, 0xba1d3330,
                                 0x83d2f293, 0xbfa4784b, 0xcbed606e};
    Pcg32 g = pcg32_novo(42);
    for (int i = 0; i < 6; i++) CONFERIR(pcg32_proximo(&g) == esperado[i], "valor %d", i);
}

static void mesma_semente_e_entradas_dao_o_mesmo_hash(void) {
    for (Modo modo = MODO_JOGO; modo <= MODO_TESTE; modo++) {
        jogo_iniciar(&jogo, 42, modo, 1000);
        jogo_iniciar(&outro, 42, modo, 1000);
        for (int i = 0; i < TOTAL_ENTRADAS; i++) {
            jogo_atualizar(&jogo, entradas[i]);
            jogo_atualizar(&outro, entradas[i]);
            CONFERIR(jogo_hash(&jogo) == jogo_hash(&outro), "divergiu no passo %d", i + 1);
        }
    }
}

static uint32_t hash_apos_600(uint32_t semente, bool parado) {
    jogo_iniciar(&jogo, semente, MODO_TESTE, 100);
    for (int i = 0; i < 600; i++) jogo_atualizar(&jogo, parado ? 0 : entradas[i]);
    return jogo_hash(&jogo);
}

static void semente_e_entradas_influenciam_o_hash(void) {
    const uint32_t base = hash_apos_600(42, false);
    CONFERIR(base != hash_apos_600(43, false), "a semente não influencia");
    CONFERIR(base != hash_apos_600(42, true), "as entradas não influenciam");
}

// Cenário pequeno e denso, com coordenadas negativas, posições repetidas, empates
// e grupos separados por exatamente uma volta da grade (4096 px).
static uint32_t cenario(Pcg32 *g, Zumbi *zumbis) {
    static const float voltas[] = {0.0f, 0.0f, 0.0f, 4096.0f, -4096.0f};
    static const float fracoes[] = {0.0f, 0.5f, 0.3f};
    const uint32_t quantidade = 1 + pcg32_ate(g, 80);
    for (uint32_t i = 0; i < quantidade; i++) {
        const float volta = voltas[pcg32_ate(g, 5)];
        const float fracao = fracoes[pcg32_ate(g, 3)];
        zumbis[i].x = (float)pcg32_ate(g, 120) - 60.0f + volta + fracao;
        zumbis[i].y = (float)pcg32_ate(g, 120) - 60.0f;
        zumbis[i].morto = pcg32_ate(g, 10) == 0;
    }
    return quantidade;
}

static float distancia2(const Zumbi *a, float x, float y) {
    const float dx = a->x - x, dy = a->y - y;
    return dx * dx + dy * dy;
}

static void grade_acha_o_mesmo_alvo_que_a_forca_bruta(void) {
    const float raios[] = {DISTANCIA_ACERTO, DISTANCIA_CONTATO, 60.0f, ALCANCE_ARMA};
    Pcg32 g = pcg32_novo(7);
    Zumbi zumbis[80];
    int achados = 0;
    for (int n = 0; n < 3000; n++) {
        const uint32_t quantidade = cenario(&g, zumbis);
        grade_montar(&grade, zumbis, quantidade);
        const float x = (float)pcg32_ate(&g, 160) - 80.0f;
        const float y = (float)pcg32_ate(&g, 160) - 80.0f;
        for (int r = 0; r < 4; r++) {
            int32_t esperado = NENHUM_ZUMBI;
            float melhor = raios[r] * raios[r];
            for (uint32_t i = 0; i < quantidade; i++) {
                const float d2 = distancia2(&zumbis[i], x, y);
                if (!zumbis[i].morto && d2 < melhor) {
                    esperado = (int32_t)i;
                    melhor = d2;
                }
            }
            const int32_t obtido = mais_proximo(&grade, zumbis, x, y, raios[r]);
            CONFERIR(obtido == esperado, "cenário %d: %d em vez de %d", n, obtido, esperado);
            achados += esperado != NENHUM_ZUMBI;
        }
    }
    CONFERIR(achados > 3000, "cenários vazios demais: %d", achados);
}

static bool sobrepostos(const Zumbi *zumbis, uint32_t i, uint32_t j) {
    return i != j && distancia2(&zumbis[i], zumbis[j].x, zumbis[j].y) <
                         DIAMETRO_ZUMBI * DIAMETRO_ZUMBI;
}

static void grade_acha_as_mesmas_colisoes_que_a_forca_bruta(void) {
    Pcg32 g = pcg32_novo(11);
    Zumbi zumbis[80];
    uint32_t total = 0;
    for (int n = 0; n < 3000; n++) {
        const uint32_t quantidade = cenario(&g, zumbis);
        grade_montar(&grade, zumbis, quantidade);
        for (uint32_t i = 0; i < quantidade; i++) {
            // Soma 1 ao que a grade acha e tira 1 do que a força bruta acha.
            int vezes[80] = {0};
            uint32_t achados = 0;
            const int32_t cx = celula(zumbis[i].x), cy = celula(zumbis[i].y);
            for (int32_t gy = cy - 1; gy <= cy + 1; gy++) {
                for (int32_t gx = cx - 1; gx <= cx + 1; gx++) {
                    const Itens itens = itens_da_celula(&grade, gx, gy);
                    for (const uint32_t *j = itens.inicio; j < itens.fim; j++) {
                        if (sobrepostos(zumbis, i, *j)) vezes[*j]++;
                    }
                }
            }
            for (uint32_t j = 0; j < quantidade; j++) {
                if (sobrepostos(zumbis, i, j)) {
                    vezes[j]--;
                    achados++;
                }
                CONFERIR(vezes[j] == 0, "cenário %d: par %u, %u", n, i, j);
            }
            // Sem vizinho sobreposto não pode haver empurrão.
            if (achados == 0) {
                const Vizinhos v = examinar_vizinhos(&grade, zumbis, i, 1.0f, 0.0f);
                CONFERIR(v.ex == 0.0f && v.ey == 0.0f && !v.bloqueado, "empurrão do nada");
            }
            total += achados;
        }
    }
    CONFERIR(total > 3000, "cenários sem colisões: %u", total);
}

static void zumbis_na_mesma_posicao_se_separam(void) {
    jogo_iniciar(&jogo, 1, MODO_TESTE, 2);
    jogo.zumbis[0] = jogo.zumbis[1] = (Zumbi){1000.0f, 0.0f, false};
    for (int i = 0; i < 60; i++) jogo_atualizar(&jogo, 0);
    const float d2 = distancia2(&jogo.zumbis[0], jogo.zumbis[1].x, jogo.zumbis[1].y);
    CONFERIR(d2 > 12.0f * 12.0f, "continuam juntos");
}

static void dez_mil_zumbis_continuam_validos_apos_3600_passos(void) {
    jogo_iniciar(&jogo, 42, MODO_TESTE, 10000);
    for (int i = 0; i < 3600; i++) jogo_atualizar(&jogo, entradas[i]);
    CONFERIR(jogo.passos == 3600 && jogo.total_zumbis == 10000, "contagens");
    CONFERIR(jogo.vida == VIDA_INICIAL, "o jogador deveria ser invencível");
    CONFERIR(isfinite(jogo.x) && isfinite(jogo.y), "jogador inválido");
    // Ninguém nasce além do raio máximo e todos andam para o jogador. A folga cobre
    // o caminho que o jogador percorre antes de os mais distantes chegarem.
    const float limite = RAIO_MIN_TESTE + 1414 + 1000;
    for (uint32_t i = 0; i < jogo.total_zumbis; i++) {
        const Zumbi *z = &jogo.zumbis[i];
        CONFERIR(fabsf(z->x - jogo.x) < limite && fabsf(z->y - jogo.y) < limite && !z->morto,
                 "zumbi %u inválido", i);
    }
    // A multidão não se comprime: no máximo alguns zumbis por célula de 16 px.
    grade_montar(&grade, jogo.zumbis, jogo.total_zumbis);
    for (int32_t c = 0; c < LADO_GRADE * LADO_GRADE; c++) {
        const Itens itens = itens_da_celula(&grade, c % LADO_GRADE, c / LADO_GRADE);
        CONFERIR(itens.fim - itens.inicio <= 8, "célula %d lotada", c);
    }
}

// Também desenha até depois da queda do herói e dos cadáveres sumirem.
static void jogador_parado_perde_e_o_estado_congela(void) {
    CONFERIR(visual_iniciar(&visual, arte, bytes_arte), "arte.bin inválido");
    jogo_iniciar(&jogo, 42, MODO_JOGO, 0);
    while (!jogo.fim) {
        jogo_atualizar(&jogo, 0);
        visual_animar(&visual, &jogo);
        CONFERIR(jogo.passos < 60 * 60 * 10, "o jogo não termina");
    }
    CONFERIR(jogo.vida == 0, "vida %d", jogo.vida);
    const uint32_t hash = jogo_hash(&jogo);
    for (int i = 0; i < 1000; i++) {
        jogo_atualizar(&jogo, DIREITA);
        visual_animar(&visual, &jogo);
        if (i % 50 == 0) visual_desenhar(&visual, &jogo, buffer);
    }
    CONFERIR(jogo_hash(&jogo) == hash, "o estado mudou depois do fim");
    CONFERIR(visual.total_cadaveres == 0 && visual.total_gotas == 0, "sobraram restos");
}

// Confere uma tabela de vetores/, até o limite de zumbis pedido.
static void conferir_tabela(const char *nome, bool sombrio, uint32_t limite) {
    FILE *f = fopen(nome, "r");
    CONFERIR(f, "não abriu %s", nome);
    char linha[200];
    unsigned modo_atual = 0, quantidade_atual = 0;
    int conferidos = 0;
    while (fgets(linha, sizeof linha, f)) {
        unsigned modo, quantidade, passos, estado = 0, tela, pontos = 0;
        if (linha[0] == '#') continue;
        const int campos = sombrio
            ? sscanf(linha, "%u %u %u %x", &modo, &quantidade, &passos, &tela) + 2
            : sscanf(linha, "%u %u %u %x %x %u", &modo, &quantidade, &passos, &estado, &tela, &pontos);
        CONFERIR(campos == 6, "linha inválida: %s", linha);
        if (quantidade > limite) continue;
        if (conferidos == 0 || modo != modo_atual || quantidade != quantidade_atual) {
            modo_atual = modo;
            quantidade_atual = quantidade;
            jogo_iniciar(&jogo, 42, modo == 0 ? MODO_JOGO : MODO_TESTE, quantidade);
            if (sombrio) visual_reiniciar(&visual);
        }
        while (jogo.passos < passos) {
            jogo_atualizar(&jogo, entradas[jogo.passos]);
            if (sombrio) visual_animar(&visual, &jogo);
        }
        if (sombrio) {
            visual_desenhar(&visual, &jogo, buffer);
        } else {
            desenhar_quadrados(&jogo, buffer);
            CONFERIR(jogo_hash(&jogo) == estado && jogo.pontos == pontos, "estado: %s", linha);
        }
        CONFERIR(hash_do_buffer() == tela, "tela: %s", linha);
        conferidos++;
    }
    fclose(f);
    CONFERIR(conferidos > 0, "%s vazio", nome);
}

static void vetores_da_simulacao(void) {
    conferir_tabela("../vetores/vetores.txt", false, 10000);
}

static void vetores_do_visual(void) {
    CONFERIR(visual_iniciar(&visual, arte, bytes_arte), "arte.bin inválido");
    conferir_tabela("../vetores/vetores_visual.txt", true, 10000);
}

static bool arte_aceita(uint32_t bytes) {
    // Uma cópia do tamanho exato, para o verificador acusar leituras além do fim.
    uint8_t *copia = malloc(bytes ? bytes : 1);
    CONFERIR(copia, "sem memória");
    memcpy(copia, arte, bytes);
    const bool aceita = visual_iniciar(&visual, copia, bytes);
    free(copia);
    return aceita;
}

static void arte_invalida_e_recusada(void) {
    CONFERIR(arte_aceita(bytes_arte), "recusou o arquivo certo");
    CONFERIR(!arte_aceita(0), "aceitou arquivo vazio");
    CONFERIR(!arte_aceita(4), "aceitou só o começo");
    CONFERIR(!arte_aceita(2000000), "aceitou arquivo cortado nas linhas");
    CONFERIR(!arte_aceita(bytes_arte - 1), "aceitou arquivo cortado no fim");
}

int main(int argc, char **argv) {
    static const struct {
        const char *nome;
        void (*executar)(void);
    } testes[] = {
#define TESTE(nome) {#nome, nome}
        TESTE(pcg32_confere_com_a_referencia_oficial),
        TESTE(mesma_semente_e_entradas_dao_o_mesmo_hash),
        TESTE(semente_e_entradas_influenciam_o_hash),
        TESTE(grade_acha_o_mesmo_alvo_que_a_forca_bruta),
        TESTE(grade_acha_as_mesmas_colisoes_que_a_forca_bruta),
        TESTE(zumbis_na_mesma_posicao_se_separam),
        TESTE(dez_mil_zumbis_continuam_validos_apos_3600_passos),
        TESTE(jogador_parado_perde_e_o_estado_congela),
        TESTE(vetores_da_simulacao),
        TESTE(vetores_do_visual),
        TESTE(arte_invalida_e_recusada),
    };
    uint32_t bytes_entradas;
    entradas = ler_arquivo("../web/entradas.bin", &bytes_entradas);
    CONFERIR(bytes_entradas == TOTAL_ENTRADAS, "entradas.bin inválido");
    arte = ler_arquivo("../web/arte.bin", &bytes_arte);

    // Sem argumento, roda todos; com um, só os que têm esse texto no nome.
    int executados = 0;
    for (size_t i = 0; i < sizeof testes / sizeof *testes; i++) {
        if (argc > 1 && !strstr(testes[i].nome, argv[1])) continue;
        testes[i].executar();
        printf("ok %s\n", testes[i].nome);
        fflush(stdout);
        executados++;
    }
    CONFERIR(executados > 0, "nenhum teste com esse nome");
    free(entradas);
    free(arte);
}
