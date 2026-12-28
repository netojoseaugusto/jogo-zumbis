#include "desenho.h"

#define ESPACO_LINHAS 64

#define COR_FUNDO 0xFF201818u
#define COR_LINHA 0xFF302626u
#define COR_ZUMBI 0xFF40B040u
#define COR_TIRO 0xFF00E0FFu
#define COR_JOGADOR 0xFFFFFFFFu

#define LADO_ZUMBI 14
#define LADO_TIRO 6
#define LADO_JOGADOR 20

static void preencher(uint32_t *inicio, int32_t quantidade, uint32_t cor) {
    for (int32_t i = 0; i < quantidade; i++) inicio[i] = cor;
}

// Fundo com linhas fixas no mapa, para que o movimento seja perceptível.
static void desenhar_fundo(uint32_t *buffer, int32_t cam_x, int32_t cam_y) {
    // Com 64, potência de 2, o `&` dá o resto não negativo também para negativos.
    const int32_t primeira = -cam_x & (ESPACO_LINHAS - 1);
    for (int32_t y = 0; y < ALTURA; y++) {
        uint32_t *linha = buffer + y * LARGURA;
        if (((y + cam_y) & (ESPACO_LINHAS - 1)) == 0) {
            preencher(linha, LARGURA, COR_LINHA);
            continue;
        }
        preencher(linha, LARGURA, COR_FUNDO);
        for (int32_t x = primeira; x < LARGURA; x += ESPACO_LINHAS) linha[x] = COR_LINHA;
    }
}

// Quadrado centrado em (x, y) do mapa, recortado nas bordas da tela.
static void quadrado(uint32_t *buffer, int32_t cam_x, int32_t cam_y, float x, float y,
                     int32_t lado, uint32_t cor) {
    const int32_t esquerda = piso(x) - cam_x - lado / 2;
    const int32_t topo = piso(y) - cam_y - lado / 2;
    const int32_t x0 = maior(esquerda, 0), x1 = menor(esquerda + lado, LARGURA);
    const int32_t y0 = maior(topo, 0), y1 = menor(topo + lado, ALTURA);
    if (x0 >= x1) return;
    for (int32_t py = y0; py < y1; py++) preencher(buffer + py * LARGURA + x0, x1 - x0, cor);
}

void desenhar_quadrados(const Jogo *jogo, uint32_t *buffer) {
    // Canto superior esquerdo da tela, em coordenadas inteiras do mapa.
    const int32_t cam_x = piso(jogo->x) - LARGURA / 2;
    const int32_t cam_y = piso(jogo->y) - ALTURA / 2;

    desenhar_fundo(buffer, cam_x, cam_y);
    for (uint32_t i = 0; i < jogo->total_zumbis; i++) {
        quadrado(buffer, cam_x, cam_y, jogo->zumbis[i].x, jogo->zumbis[i].y, LADO_ZUMBI, COR_ZUMBI);
    }
    for (uint32_t i = 0; i < jogo->total_tiros; i++) {
        quadrado(buffer, cam_x, cam_y, jogo->tiros[i].x, jogo->tiros[i].y, LADO_TIRO, COR_TIRO);
    }
    quadrado(buffer, cam_x, cam_y, jogo->x, jogo->y, LADO_JOGADOR, COR_JOGADOR);
}
