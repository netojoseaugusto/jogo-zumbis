// A mesma API dos .wasm (veja API.md), com funções comuns de JavaScript.
//
// `memory.buffer` e os "ponteiros" imitam a memória do WASM, para que a página,
// o modo de teste e o conferidor tratem esta versão como as outras.

import { ALTURA, LARGURA, desenhar as desenharQuadrados } from "./desenho.js";
import { Jogo, MODO_JOGO, MODO_TESTE } from "./simulacao.js";
import { Visual, lerArte } from "./visual.js";

const BYTES_TELA = LARGURA * ALTURA * 4;

/** Começa com a tela; durante a carga, a arte vem logo depois dela. */
export const memory = { buffer: new ArrayBuffer(BYTES_TELA) };

let tela = new Int32Array(memory.buffer, 0, LARGURA * ALTURA);
let jogo = new Jogo(0, MODO_JOGO, 0);
let visual = null;

function trocarMemoria(bytes) {
  memory.buffer = new ArrayBuffer(bytes);
  tela = new Int32Array(memory.buffer, 0, LARGURA * ALTURA);
}

/** modo 0 = jogo; qualquer outro valor = teste com `quantidade` zumbis. */
export function iniciar(semente, modo, quantidade) {
  jogo = new Jogo(semente >>> 0, modo === 0 ? MODO_JOGO : MODO_TESTE, quantidade >>> 0);
  visual?.reiniciar(jogo);
}

export function atualizar(entrada) {
  jogo.atualizar(entrada);
}

export function desenhar() {
  if (visual) visual.desenhar(jogo, tela);
  else desenharQuadrados(jogo, tela);
}

/** Reserva espaço para a página copiar o arquivo arte.bin. */
export function reservar_arte(bytes) {
  trocarMemoria(BYTES_TELA + bytes);
  return BYTES_TELA;
}

/**
 * Lê a arte copiada e liga o visual sombrio. Devolve 1 se deu certo; senão 0,
 * e o desenho continua com quadrados.
 */
export function usar_arte() {
  const arte = lerArte(memory.buffer.slice(BYTES_TELA));
  trocarMemoria(BYTES_TELA);
  visual = arte && new Visual(arte, jogo);
  return visual ? 1 : 0;
}

/** Avança as animações; chamar uma vez depois de cada atualizar(). */
export function animar() {
  visual?.animar(jogo);
}

export const ponteiro_buffer = () => 0;
export const vida = () => jogo.vida;
export const pontuacao = () => jogo.pontos;
/** 0 = jogando; 1 = fim de jogo. */
export const estado = () => (jogo.fim ? 1 : 0);
export const passos = () => jogo.passos;
export const onda = () => jogo.onda();
export const quantidade_zumbis = () => jogo.zumbis.quantidade;
export const hash_estado = () => jogo.hash();
