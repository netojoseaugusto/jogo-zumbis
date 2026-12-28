// Gerador PCG32 (PCG-XSH-RR 64/32), igual à versão mínima em C de pcg-random.org.
//
// JavaScript não tem inteiro de 64 bits rápido (BigInt aloca memória a cada
// conta), então o estado fica em duas metades de 32 bits.

// 6364136223846793005 em duas metades.
const MULT_ALTO = 0x5851f42d;
const MULT_BAIXO = 0x4c957f2d;
/** Sequência 54, a mesma do exemplo oficial: (54 << 1) | 1. */
const INCREMENTO = 109;

/** 32 bits altos do produto de dois u32, em partes de 16 bits. */
function produtoAlto(a, b) {
  const a0 = a & 0xffff, a1 = a >>> 16;
  const b0 = b & 0xffff, b1 = b >>> 16;
  const meio = a1 * b0 + ((a0 * b0) >>> 16);
  const meio2 = a0 * b1 + (meio & 0xffff);
  return (a1 * b1 + Math.floor(meio / 65536) + Math.floor(meio2 / 65536)) >>> 0;
}

export class Pcg32 {
  constructor(semente) {
    this.alto = 0;
    this.baixo = 0;
    this.proximo();
    this.#somar(semente >>> 0);
    this.proximo();
  }

  #somar(v) {
    const soma = this.baixo + v;
    this.baixo = soma >>> 0;
    if (soma > 0xffffffff) this.alto = (this.alto + 1) >>> 0;
  }

  /** Próximo u32. */
  proximo() {
    const alto = this.alto, baixo = this.baixo;
    // estado = estado * MULTIPLICADOR + INCREMENTO, com volta em 64 bits.
    this.alto = (produtoAlto(baixo, MULT_BAIXO)
      + Math.imul(baixo, MULT_ALTO) + Math.imul(alto, MULT_BAIXO)) >>> 0;
    this.baixo = Math.imul(baixo, MULT_BAIXO) >>> 0;
    this.#somar(INCREMENTO);
    // ((antigo >> 18) ^ antigo) >> 27, só os 32 bits baixos.
    const xAlto = (alto >>> 18) ^ alto;
    const xBaixo = ((alto << 14) | (baixo >>> 18)) ^ baixo;
    const misturado = (xAlto << 5) | (xBaixo >>> 27);
    const rotacao = alto >>> 27;
    return ((misturado >>> rotacao) | (misturado << (-rotacao & 31))) >>> 0;
  }

  /** Inteiro em 0..limite, por multiplicação e deslocamento. */
  ate(limite) {
    return produtoAlto(this.proximo(), limite);
  }
}
