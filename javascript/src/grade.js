// Grade espacial sobre um mapa sem limites.
//
// São 256x256 células de 16 px. A coordenada da célula dá a volta (`& 255`),
// então zumbis distantes podem cair na mesma célula. Isso não altera nenhum
// resultado, porque quem consulta sempre confere a distância real.

const f32 = Math.fround;

const TAMANHO_CELULA = 16;
const LADO = 256;
const MASCARA = LADO - 1;

/** Coordenada de célula (sem dar a volta) de uma posição. */
export function celula(v) {
  return Math.floor(f32(v / TAMANHO_CELULA)) | 0;
}

/** Posição da célula no vetor `inicio`. */
export function indice(cx, cy) {
  return (cy & MASCARA) * LADO + (cx & MASCARA);
}

export class Grade {
  constructor(capacidade) {
    /** A célula `c` ocupa `itens[inicio[c]]` até antes de `itens[inicio[c + 1]]`. */
    this.inicio = new Int32Array(LADO * LADO + 1);
    /** Índices de zumbis, agrupados por célula e crescentes dentro de cada uma. */
    this.itens = new Int32Array(capacidade);
  }

  /** Ordenação por contagem: conta, acumula e distribui. */
  montar(zumbis) {
    const { inicio, itens } = this;
    const { x, y, quantidade } = zumbis;
    inicio.fill(0);
    for (let i = 0; i < quantidade; i++) {
      inicio[indice(celula(x[i]), celula(y[i]))]++;
    }
    // Cada posição passa a guardar o FIM da sua célula.
    let soma = 0;
    for (let c = 0; c < inicio.length; c++) {
      soma += inicio[c];
      inicio[c] = soma;
    }
    // De trás para frente, cada fim recua até virar o início da célula.
    for (let i = quantidade - 1; i >= 0; i--) {
      const c = indice(celula(x[i]), celula(y[i]));
      const posicao = inicio[c] - 1;
      inicio[c] = posicao;
      itens[posicao] = i;
    }
  }

  /**
   * Índice do zumbi vivo mais próximo com distância menor que `raio`, ou -1.
   * Em caso de empate vence o menor índice.
   */
  maisProximo(zumbis, px, py, raio) {
    const { inicio, itens } = this;
    const { x, y, morto } = zumbis;
    const cx0 = celula(f32(px - raio)), cx1 = celula(f32(px + raio));
    const cy0 = celula(f32(py - raio)), cy1 = celula(f32(py + raio));
    let melhor = -1;
    let melhorD2 = f32(raio * raio);
    for (let cy = cy0; cy <= cy1; cy++) {
      for (let cx = cx0; cx <= cx1; cx++) {
        const c = indice(cx, cy);
        const fim = inicio[c + 1];
        for (let k = inicio[c]; k < fim; k++) {
          const j = itens[k];
          if (morto[j] !== 0) continue;
          const dx = f32(x[j] - px);
          const dy = f32(y[j] - py);
          const d2 = f32(f32(dx * dx) + f32(dy * dy));
          // Sem alvo ainda, melhor é -1 e `j < melhor` é sempre falso.
          if (d2 < melhorD2 || (d2 === melhorD2 && j < melhor)) {
            melhor = j;
            melhorD2 = d2;
          }
        }
      }
    }
    return melhor;
  }
}
