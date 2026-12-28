#include "grade.h"

// Ordenação por contagem: conta, acumula e distribui.
void grade_montar(Grade *g, const Zumbi *zumbis, uint32_t quantidade) {
    const uint32_t posicoes = LADO_GRADE * LADO_GRADE + 1;
    for (uint32_t c = 0; c < posicoes; c++) g->inicio[c] = 0;
    for (uint32_t i = 0; i < quantidade; i++) {
        g->inicio[indice_celula(celula(zumbis[i].x), celula(zumbis[i].y))]++;
    }
    // Cada posição passa a guardar o FIM da sua célula.
    uint32_t soma = 0;
    for (uint32_t c = 0; c < posicoes; c++) {
        soma += g->inicio[c];
        g->inicio[c] = soma;
    }
    // De trás para frente, cada fim recua até virar o início da célula.
    for (uint32_t i = quantidade; i-- > 0;) {
        uint32_t c = indice_celula(celula(zumbis[i].x), celula(zumbis[i].y));
        g->itens[--g->inicio[c]] = i;
    }
}

int32_t mais_proximo(const Grade *g, const Zumbi *zumbis, float x, float y, float raio) {
    int32_t melhor = NENHUM_ZUMBI;
    float melhor_d2 = raio * raio;
    const int32_t cx0 = celula(x - raio), cx1 = celula(x + raio);
    const int32_t cy0 = celula(y - raio), cy1 = celula(y + raio);
    for (int32_t cy = cy0; cy <= cy1; cy++) {
        for (int32_t cx = cx0; cx <= cx1; cx++) {
            Itens itens = itens_da_celula(g, cx, cy);
            for (const uint32_t *item = itens.inicio; item < itens.fim; item++) {
                int32_t j = (int32_t)*item;
                const Zumbi *z = &zumbis[j];
                if (z->morto) continue;
                float dx = z->x - x;
                float dy = z->y - y;
                float d2 = dx * dx + dy * dy;
                // Sem nenhum achado, melhor é -1 e `j < melhor` é falso.
                if (d2 < melhor_d2 || (d2 == melhor_d2 && j < melhor)) {
                    melhor = j;
                    melhor_d2 = d2;
                }
            }
        }
    }
    return melhor;
}
