// Visual sombrio: cena com câmera inclinada, montada com os sprites de arte.bin.
//
// Só lê a simulação, nunca a altera. Usa inteiros na mistura de cores e `float`
// sem funções trigonométricas, então a imagem também é reproduzível bit a bit.
#ifndef VISUAL_H
#define VISUAL_H

#include <stdbool.h>
#include <stdint.h>

#include "aleatorio.h"
#include "desenho.h"
#include "simulacao.h"

#define CHAO_L 1024
#define CHAO_A 512

#define GOTAS_POR_MORTE 10
#define MAXIMO_CADAVERES 400
// Uma gota cai em menos de PASSOS_TIRO passos. Nesse tempo morrem no máximo os
// alvos dos tiros já no ar e dos disparados no período.
#define MAXIMO_GOTAS (3 * MAXIMO_TIROS * GOTAS_POR_MORTE)
// Linhas de tela acima e abaixo da área visível em que ainda há personagens.
#define FOLGA 90
#define LINHAS_ORDENADAS (ALTURA + 2 * FOLGA)

// Estas duas estruturas têm o mesmo formato, byte a byte, que em arte.bin.
typedef struct {
    // Posição da primeira linha na tabela de linhas.
    uint32_t linha;
    int16_t ox, oy, largura, altura;
} Sprite;

// Trecho visível de uma linha de um sprite.
typedef struct {
    uint32_t pixel;
    uint16_t x, quantidade;
} Linha;

typedef struct {
    // Apontam para dentro do arquivo, que precisa continuar na memória.
    const uint32_t *paletas;
    const Sprite *sprites;
    const Linha *linhas;
    // Dois bytes por pixel: índice de cor e opacidade.
    const uint8_t *pixels;
    // O chão é convertido de 3 para 4 bytes por pixel.
    uint32_t chao[CHAO_L * CHAO_A];
} Arte;

// Aparência de um zumbi, na mesma posição da lista da simulação.
typedef struct {
    float x, y, fase;
    uint8_t dir;
    // Dois modelos vezes quatro paletas.
    uint8_t tipo;
} Corpo;

typedef struct {
    float x, y;
    uint8_t dir, tipo, poca;
    uint32_t idade;
} Cadaver;

typedef struct {
    float x, y, z, vx, vy, vz;
} Gota;

// Como Jogo, é um bloco só, de tamanho fixo, para ficar em memória estática.
typedef struct {
    Arte arte;
    // Fator de luz por pixel e canal; 128 = cor original.
    uint8_t luz[LARGURA * ALTURA][4];
    Pcg32 sorteio;
    uint32_t relogio;
    uint32_t total_corpos, total_cadaveres, total_gotas;
    Corpo corpos[MAXIMO_ZUMBIS_TESTE];
    Cadaver cadaveres[MAXIMO_CADAVERES];
    Gota gotas[MAXIMO_GOTAS];
    Corpo heroi;
    bool heroi_andando;
    uint32_t desde_tiro, desde_fim;
    // Ordenação por linha da tela: primeiro de cada linha e próximo de cada um.
    uint32_t primeiro[LINHAS_ORDENADAS];
    uint32_t proximo[MAXIMO_ZUMBIS_TESTE + 1];
} Visual;

// Lê o conteúdo de arte.bin e prepara o visual; devolve falso se o formato não
// conferir. `arquivo` precisa ter alinhamento de 4 bytes e continuar na memória.
bool visual_iniciar(Visual *v, const uint8_t *arquivo, uint32_t bytes);

// Chamado a cada nova partida.
void visual_reiniciar(Visual *v);

// Avança as animações. Deve ser chamado uma vez depois de cada passo.
void visual_animar(Visual *v, const Jogo *jogo);

void visual_desenhar(Visual *v, const Jogo *jogo, uint32_t *buffer);

#endif
