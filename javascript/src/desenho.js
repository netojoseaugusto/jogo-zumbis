// Desenha o estado num buffer RGBA. Não altera a simulação.

export const LARGURA = 960;
export const ALTURA = 540;
const ESPACO_LINHAS = 64;

// Cada pixel é um inteiro de 32 bits little-endian: 0xAABBGGRR vira os bytes
// R, G, B, A. O buffer é um Int32Array, porque inteiros com sinal são os que o
// motor de JavaScript guarda sem converter para 64 bits; daí o `| 0`.
const COR_FUNDO = 0xff201818 | 0;
const COR_LINHA = 0xff302626 | 0;
const COR_ZUMBI = 0xff40b040 | 0;
const COR_TIRO = 0xff00e0ff | 0;
const COR_JOGADOR = 0xffffffff | 0;

const LADO_ZUMBI = 14;
const LADO_TIRO = 6;
const LADO_JOGADOR = 20;

/** Resto sempre de 0 a n - 1, também para negativos. */
export function mod(v, n) {
  const r = v % n;
  return (r < 0 ? r + n : r) | 0;
}

export function desenhar(jogo, buffer) {
  // Canto superior esquerdo da tela, em coordenadas inteiras do mapa.
  const camX = Math.floor(jogo.x) - LARGURA / 2;
  const camY = Math.floor(jogo.y) - ALTURA / 2;

  desenharFundo(buffer, camX, camY);
  const { x, y, quantidade } = jogo.zumbis;
  for (let i = 0; i < quantidade; i++) {
    quadrado(buffer, camX, camY, x[i], y[i], LADO_ZUMBI, COR_ZUMBI);
  }
  for (const t of jogo.tiros) {
    quadrado(buffer, camX, camY, t.x, t.y, LADO_TIRO, COR_TIRO);
  }
  quadrado(buffer, camX, camY, jogo.x, jogo.y, LADO_JOGADOR, COR_JOGADOR);
}

/** Fundo com linhas fixas no mapa, para que o movimento seja perceptível. */
function desenharFundo(buffer, camX, camY) {
  buffer.fill(COR_FUNDO);
  const primeira = mod(-camX, ESPACO_LINHAS);
  for (let y = 0; y < ALTURA; y++) {
    const base = y * LARGURA;
    if (mod(y + camY, ESPACO_LINHAS) === 0) {
      buffer.fill(COR_LINHA, base, base + LARGURA);
      continue;
    }
    for (let x = primeira; x < LARGURA; x += ESPACO_LINHAS) buffer[base + x] = COR_LINHA;
  }
}

/** Quadrado centrado em (x, y) do mapa, recortado nas bordas da tela. */
function quadrado(buffer, camX, camY, x, y, lado, cor) {
  const esquerda = Math.floor(x) - camX - lado / 2;
  const topo = Math.floor(y) - camY - lado / 2;
  const x0 = Math.max(esquerda, 0), x1 = Math.min(esquerda + lado, LARGURA);
  const y0 = Math.max(topo, 0), y1 = Math.min(topo + lado, ALTURA);
  for (let py = y0; py < y1; py++) {
    const base = py * LARGURA;
    for (let p = base + x0; p < base + x1; p++) buffer[p] = cor;
  }
}
