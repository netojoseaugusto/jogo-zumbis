// Regras do jogo. Um passo equivale a 1/60 s; velocidades em pixels por passo.
//
// Os números de JavaScript têm 64 bits. Para dar o mesmo resultado que a conta
// em 32 bits, cada operação passa por Math.fround (aqui, `f32`). Guardar num
// Float32Array também arredonda.

import { Pcg32 } from "./aleatorio.js";
import { Grade, celula, indice } from "./grade.js";

const f32 = Math.fround;

export const VELOCIDADE_JOGADOR = 2.5;
export const DIAGONAL = f32(0.70710677);
export const VIDA_INICIAL = 100;

export const VELOCIDADE_ZUMBI = 1.5;
export const DIAMETRO_ZUMBI = 16;
/** Fração da sobreposição corrigida por zumbi e por vizinho em cada passo. */
export const FORCA_EMPURRAO = 0.25;
/** Limite do empurrão em cada eixo por passo. */
export const EMPURRAO_MAXIMO = 4;
/** Um vizinho à frente mais perto que isto impede o zumbi de andar. */
export const DISTANCIA_BLOQUEIO = 14;
/** O zumbi para de andar a esta distância do jogador. */
export const DISTANCIA_PARADA = 16;

export const DISTANCIA_CONTATO = 18;
export const DANO_CONTATO = 10;
export const PASSOS_INVULNERAVEL = 30;

export const ALCANCE_ARMA = 320;
export const PASSOS_RECARGA = 10;
export const VELOCIDADE_TIRO = 10;
export const PASSOS_TIRO = 40;
export const DISTANCIA_ACERTO = 11;
export const PONTOS_POR_ZUMBI = 10;

export const PASSOS_POR_ONDA = 1800;
export const PASSOS_ENTRE_GRUPOS = 30;
export const MAXIMO_ZUMBIS_JOGO = 5000;
export const RAIO_MIN_JOGO = 560;
export const RAIO_MAX_JOGO = 640;

export const MAXIMO_ZUMBIS_TESTE = 100000;
export const RAIO_MIN_TESTE = 160;

export const CIMA = 1;
export const BAIXO = 2;
export const ESQUERDA = 4;
export const DIREITA = 8;

export const MODO_JOGO = 0;
export const MODO_TESTE = 1;

/** Lista de zumbis: um vetor por campo, com capacidade fixa. */
export class Zumbis {
  constructor(capacidade) {
    this.quantidade = 0;
    this.x = new Float32Array(capacidade);
    this.y = new Float32Array(capacidade);
    /** 1 apenas entre o acerto e o fim do mesmo passo. */
    this.morto = new Uint8Array(capacidade);
  }
}

/** Resultado de examinarVizinhos: soma dos empurrões recebidos, já limitada. */
export const empurrao = new Float32Array(2);

/**
 * Examina os vizinhos sobrepostos ao zumbi `i`, que quer andar na direção
 * (alvoX, alvoY). Escreve em `empurrao` e devolve se há alguém logo à frente.
 * Quem está bloqueado espera em vez de andar; sem isso, a pressão de milhares
 * de zumbis comprimiria o centro.
 */
export function examinarVizinhos(grade, zumbis, i, alvoX, alvoY) {
  const { inicio, itens } = grade;
  const zx = zumbis.x, zy = zumbis.y;
  const x = zx[i], y = zy[i];
  const cx = celula(x), cy = celula(y);
  let ex = f32(0), ey = f32(0);
  let bloqueado = false;
  for (let gy = cy - 1; gy <= cy + 1; gy++) {
    for (let gx = cx - 1; gx <= cx + 1; gx++) {
      const c = indice(gx, gy);
      const fim = inicio[c + 1];
      for (let k = inicio[c]; k < fim; k++) {
        const j = itens[k];
        if (j === i) continue;
        const dx = f32(x - zx[j]);
        const dy = f32(y - zy[j]);
        const d2 = f32(f32(dx * dx) + f32(dy * dy));
        if (d2 >= DIAMETRO_ZUMBI * DIAMETRO_ZUMBI) continue;
        // (dx, dy) aponta do vizinho para `i`: produto negativo = à frente.
        if (d2 < DISTANCIA_BLOQUEIO * DISTANCIA_BLOQUEIO
            && f32(f32(dx * alvoX) + f32(dy * alvoY)) < 0) {
          bloqueado = true;
        }
        if (d2 > 0) {
          const d = f32(Math.sqrt(d2));
          const f = f32(f32(f32(DIAMETRO_ZUMBI - d) * FORCA_EMPURRAO) / d);
          ex = f32(ex + f32(dx * f));
          ey = f32(ey + f32(dy * f));
        } else if (i < j) {
          // Mesma posição: o de menor índice vai para a esquerda.
          ex = f32(ex - DIAMETRO_ZUMBI * FORCA_EMPURRAO);
        } else {
          ex = f32(ex + DIAMETRO_ZUMBI * FORCA_EMPURRAO);
        }
      }
    }
  }
  empurrao[0] = Math.max(-EMPURRAO_MAXIMO, Math.min(EMPURRAO_MAXIMO, ex));
  empurrao[1] = Math.max(-EMPURRAO_MAXIMO, Math.min(EMPURRAO_MAXIMO, ey));
  return bloqueado;
}

export class Jogo {
  constructor(semente, modo, quantidade) {
    quantidade = Math.max(1, Math.min(MAXIMO_ZUMBIS_TESTE, quantidade));
    this.modo = modo;
    this.passos = 0;
    this.fim = false;
    this.vida = VIDA_INICIAL;
    this.pontos = 0;
    this.recarga = 0;
    this.invulneravel = 0;
    this.x = 0;
    this.y = 0;
    this.sorteio = new Pcg32(semente);
    this.capacidade = modo === MODO_JOGO ? MAXIMO_ZUMBIS_JOGO : quantidade;
    this.zumbis = new Zumbis(this.capacidade);
    /** Objetos {x, y, vx, vy, passos}. São poucos por vez. */
    this.tiros = [];
    /**
     * Índices (na lista antes da retirada) dos zumbis mortos no último passo.
     * Só o desenho usa este campo e os dois próximos; eles não entram no hash.
     */
    this.mortos = [];
    /** Direção do último disparo. */
    this.miraX = 0;
    this.miraY = 1;
    this.raioMin = modo === MODO_JOGO ? RAIO_MIN_JOGO : RAIO_MIN_TESTE;
    // No teste a área cresce com a quantidade, mantendo a densidade inicial.
    this.raioMax = modo === MODO_JOGO ? RAIO_MAX_JOGO
      : RAIO_MIN_TESTE + Math.floor(Math.sqrt(quantidade * 200));
    this.grade = new Grade(this.capacidade);
    /** Posições calculadas em moverZumbis, aplicadas só no final da fase. */
    this.novasX = new Float32Array(this.capacidade);
    this.novasY = new Float32Array(this.capacidade);
    if (modo === MODO_TESTE) {
      for (let i = 0; i < quantidade; i++) this.#sortearZumbi(i);
      this.zumbis.quantidade = quantidade;
    }
  }

  onda() {
    return 1 + Math.floor(this.passos / PASSOS_POR_ONDA);
  }

  /** Avança um passo. A ordem das fases faz parte da especificação. */
  atualizar(entrada) {
    this.mortos.length = 0;
    if (this.fim) return;
    this.#moverJogador(entrada);
    this.#criarOnda();
    this.grade.montar(this.zumbis);
    this.#atirar();
    this.#moverTiros();
    this.#causarDano();
    this.#moverZumbis();
    this.#retirarMortos();
    this.passos++;
  }

  #moverJogador(entrada) {
    const ligado = (bit) => ((entrada & bit) !== 0 ? 1 : 0);
    const dx = ligado(DIREITA) - ligado(ESQUERDA);
    const dy = ligado(BAIXO) - ligado(CIMA);
    let passo = VELOCIDADE_JOGADOR;
    if (dx !== 0 && dy !== 0) passo = f32(passo * DIAGONAL);
    this.x = f32(this.x + f32(dx * passo));
    this.y = f32(this.y + f32(dy * passo));
  }

  #criarOnda() {
    if (this.modo === MODO_TESTE || this.passos % PASSOS_ENTRE_GRUPOS !== 0) return;
    const { zumbis } = this;
    for (let n = this.onda(); n > 0 && zumbis.quantidade < MAXIMO_ZUMBIS_JOGO; n--) {
      this.#sortearZumbi(zumbis.quantidade);
      zumbis.quantidade++;
    }
  }

  /**
   * Põe um zumbi novo na posição `i` da lista. Sorteia pontos inteiros num
   * quadrado até um deles cair no anel em volta do jogador, o que dispensa
   * seno e cosseno.
   */
  #sortearZumbi(i) {
    const { raioMin, raioMax, sorteio, zumbis } = this;
    const lado = 2 * raioMax + 1;
    for (;;) {
      const dx = sorteio.ate(lado) - raioMax;
      const dy = sorteio.ate(lado) - raioMax;
      const d2 = dx * dx + dy * dy;
      if (d2 >= raioMin * raioMin && d2 <= raioMax * raioMax) {
        zumbis.x[i] = this.x + dx;
        zumbis.y[i] = this.y + dy;
        zumbis.morto[i] = 0;
        return;
      }
    }
  }

  #atirar() {
    if (this.recarga > 0) this.recarga--;
    if (this.recarga > 0) return;
    const { zumbis, x, y } = this;
    const alvo = this.grade.maisProximo(zumbis, x, y, ALCANCE_ARMA);
    if (alvo < 0) return;
    const dx = f32(zumbis.x[alvo] - x);
    const dy = f32(zumbis.y[alvo] - y);
    const d2 = f32(f32(dx * dx) + f32(dy * dy));
    let vx = VELOCIDADE_TIRO, vy = 0;
    if (d2 > 0) {
      const d = f32(Math.sqrt(d2));
      vx = f32(f32(dx / d) * VELOCIDADE_TIRO);
      vy = f32(f32(dy / d) * VELOCIDADE_TIRO);
    }
    this.tiros.push({ x, y, vx, vy, passos: PASSOS_TIRO });
    this.miraX = vx;
    this.miraY = vy;
    this.recarga = PASSOS_RECARGA;
  }

  #moverTiros() {
    const { tiros, zumbis, grade } = this;
    let mantidos = 0;
    for (let i = 0; i < tiros.length; i++) {
      const t = tiros[i];
      t.x = f32(t.x + t.vx);
      t.y = f32(t.y + t.vy);
      t.passos--;
      const alvo = grade.maisProximo(zumbis, t.x, t.y, DISTANCIA_ACERTO);
      if (alvo >= 0) {
        zumbis.morto[alvo] = 1;
        this.pontos += PONTOS_POR_ZUMBI;
      } else if (t.passos > 0) {
        tiros[mantidos++] = t;
      }
    }
    tiros.length = mantidos;
  }

  #causarDano() {
    if (this.invulneravel > 0) this.invulneravel--;
    if (this.invulneravel > 0) return;
    if (this.grade.maisProximo(this.zumbis, this.x, this.y, DISTANCIA_CONTATO) >= 0) {
      this.invulneravel = PASSOS_INVULNERAVEL;
      if (this.modo === MODO_JOGO) {
        this.vida -= DANO_CONTATO;
        this.fim = this.vida <= 0;
      }
    }
  }

  /** Todos leem as posições do início da fase; as novas entram só no final. */
  #moverZumbis() {
    const { grade, zumbis, novasX, novasY } = this;
    const jx = f32(this.x), jy = f32(this.y);
    const { x, y, quantidade } = zumbis;
    for (let i = 0; i < quantidade; i++) {
      const dx = f32(jx - x[i]);
      const dy = f32(jy - y[i]);
      const d2 = f32(f32(dx * dx) + f32(dy * dy));
      const bloqueado = examinarVizinhos(grade, zumbis, i, dx, dy);
      let nx = f32(x[i] + empurrao[0]);
      let ny = f32(y[i] + empurrao[1]);
      if (!bloqueado && d2 >= DISTANCIA_PARADA * DISTANCIA_PARADA) {
        const d = f32(Math.sqrt(d2));
        nx = f32(nx + f32(f32(dx / d) * VELOCIDADE_ZUMBI));
        ny = f32(ny + f32(f32(dy / d) * VELOCIDADE_ZUMBI));
      }
      novasX[i] = nx;
      novasY[i] = ny;
    }
    for (let i = 0; i < quantidade; i++) {
      x[i] = novasX[i];
      y[i] = novasY[i];
    }
  }

  #retirarMortos() {
    const { zumbis, mortos } = this;
    const { x, y, morto, quantidade } = zumbis;
    for (let i = 0; i < quantidade; i++) {
      if (morto[i] !== 0) mortos.push(i);
    }
    if (mortos.length === 0) return;
    if (this.modo === MODO_TESTE) {
      for (const i of mortos) this.#sortearZumbi(i);
      return;
    }
    let mantidos = 0;
    for (let i = 0; i < quantidade; i++) {
      if (morto[i] !== 0) continue;
      x[mantidos] = x[i];
      y[mantidos] = y[i];
      morto[mantidos] = 0;
      mantidos++;
    }
    zumbis.quantidade = mantidos;
  }

  /** FNV-1a de 32 bits sobre todo o estado que influencia os próximos passos. */
  hash() {
    const { zumbis, tiros, sorteio } = this;
    const h = new Fnv();
    h.u32(this.passos);
    h.u32(this.fim ? 1 : 0);
    h.u32(this.vida);
    h.u32(this.pontos);
    h.u32(this.recarga);
    h.u32(this.invulneravel);
    h.f32(this.x);
    h.f32(this.y);
    h.u32(sorteio.baixo);
    h.u32(sorteio.alto);
    h.u32(zumbis.quantidade);
    for (let i = 0; i < zumbis.quantidade; i++) {
      h.f32(zumbis.x[i]);
      h.f32(zumbis.y[i]);
    }
    h.u32(tiros.length);
    for (const t of tiros) {
      h.f32(t.x);
      h.f32(t.y);
      h.f32(t.vx);
      h.f32(t.vy);
      h.u32(t.passos);
    }
    return h.valor >>> 0;
  }
}

/** Dá acesso aos bits de um f32. */
const comoF32 = new Float32Array(1);
const comoU32 = new Uint32Array(comoF32.buffer);

class Fnv {
  constructor() {
    this.valor = 2166136261 | 0;
  }

  u32(v) {
    for (let bits = 0; bits < 32; bits += 8) {
      this.valor = Math.imul(this.valor ^ ((v >>> bits) & 255), 16777619);
    }
  }

  f32(v) {
    comoF32[0] = v;
    this.u32(comoU32[0]);
  }
}
