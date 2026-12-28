// Gerador PCG32 (PCG-XSH-RR 64/32), igual à versão mínima em C de pcg-random.org.
#ifndef ALEATORIO_H
#define ALEATORIO_H

#include <stdint.h>

#define PCG32_MULTIPLICADOR 6364136223846793005u
// Sequência 54, a mesma do exemplo oficial: (54 << 1) | 1.
#define PCG32_INCREMENTO 109u

typedef struct {
    uint64_t estado;
} Pcg32;

static inline uint32_t pcg32_proximo(Pcg32 *g) {
    uint64_t antigo = g->estado;
    g->estado = antigo * PCG32_MULTIPLICADOR + PCG32_INCREMENTO;
    uint32_t misturado = (uint32_t)(((antigo >> 18) ^ antigo) >> 27);
    uint32_t rotacao = (uint32_t)(antigo >> 59);
    return (misturado >> rotacao) | (misturado << (-rotacao & 31));
}

static inline Pcg32 pcg32_novo(uint32_t semente) {
    Pcg32 g = {0};
    pcg32_proximo(&g);
    g.estado += semente;
    pcg32_proximo(&g);
    return g;
}

// Inteiro em 0..limite-1, por multiplicação e deslocamento.
static inline uint32_t pcg32_ate(Pcg32 *g, uint32_t limite) {
    return (uint32_t)(((uint64_t)pcg32_proximo(g) * limite) >> 32);
}

#endif
