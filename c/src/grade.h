// Grade espacial sobre um mapa sem limites.
//
// São 256x256 células de 16 px. A coordenada da célula dá a volta (`& 255`),
// então zumbis distantes podem cair na mesma célula. Isso não altera nenhum
// resultado, porque quem consulta sempre confere a distância real.
#ifndef GRADE_H
#define GRADE_H

#include <stdbool.h>
#include <stdint.h>

#include "matematica.h"

#define MAXIMO_ZUMBIS_TESTE 100000

#define TAMANHO_CELULA 16.0f
#define LADO_GRADE 256
#define MASCARA_GRADE (LADO_GRADE - 1)
#define NENHUM_ZUMBI (-1)

typedef struct {
    float x, y;
    // Verdadeiro apenas entre o acerto e o fim do mesmo passo.
    bool morto;
} Zumbi;

typedef struct {
    // A célula `c` ocupa itens[inicio[c]] até itens[inicio[c + 1] - 1].
    uint32_t inicio[LADO_GRADE * LADO_GRADE + 1];
    // Índices de zumbis, agrupados por célula e crescentes dentro de cada uma.
    uint32_t itens[MAXIMO_ZUMBIS_TESTE];
} Grade;

// Índices guardados numa célula: de `inicio` até antes de `fim`.
typedef struct {
    const uint32_t *inicio, *fim;
} Itens;

// Coordenada de célula (sem dar a volta) de uma posição.
static inline int32_t celula(float v) { return piso(v / TAMANHO_CELULA); }

static inline uint32_t indice_celula(int32_t cx, int32_t cy) {
    return (uint32_t)(cy & MASCARA_GRADE) * LADO_GRADE + (uint32_t)(cx & MASCARA_GRADE);
}

static inline Itens itens_da_celula(const Grade *g, int32_t cx, int32_t cy) {
    uint32_t c = indice_celula(cx, cy);
    return (Itens){g->itens + g->inicio[c], g->itens + g->inicio[c + 1]};
}

void grade_montar(Grade *g, const Zumbi *zumbis, uint32_t quantidade);

// Índice do zumbi vivo mais próximo com distância menor que `raio`, ou
// NENHUM_ZUMBI. Em caso de empate vence o menor índice.
int32_t mais_proximo(const Grade *g, const Zumbi *zumbis, float x, float y, float raio);

#endif
