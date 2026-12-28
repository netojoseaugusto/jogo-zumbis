// Desenho com quadrados num buffer RGBA. Não altera a simulação.
#ifndef DESENHO_H
#define DESENHO_H

#include <stdint.h>

#include "simulacao.h"

#define LARGURA 960
#define ALTURA 540

// Cada pixel é um u32 little-endian: 0xAABBGGRR vira os bytes R, G, B, A.
void desenhar_quadrados(const Jogo *jogo, uint32_t *buffer);

#endif
