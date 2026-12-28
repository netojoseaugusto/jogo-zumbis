// Compara a tela com a do .wasm em Rust nos casos que vetores/ não cobre:
// golpes, fim de jogo, reinício e arte inválida.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import * as js from "../src/api.js";

const web = new URL("../../web/", import.meta.url);
const arte = readFileSync(new URL("arte.bin", web));
const { instance } = await WebAssembly.instantiate(readFileSync(new URL("jogo.wasm", web)));
const rust = instance.exports;

function carregarArte(versao, bytes) {
  const destino = versao.reservar_arte(bytes.length);
  new Uint8Array(versao.memory.buffer, destino, bytes.length).set(bytes);
  return versao.usar_arte();
}

function tela(versao) {
  versao.desenhar();
  return Buffer.from(versao.memory.buffer, versao.ponteiro_buffer(), 960 * 540 * 4);
}

test("arte inválida é recusada e o desenho segue com quadrados", () => {
  assert.equal(carregarArte(js, new Uint8Array(0)), 0);
  assert.equal(carregarArte(js, arte.subarray(0, 5000)), 0);
  assert.equal(carregarArte(js, arte.subarray(0, arte.length - 2)), 0);
  js.iniciar(42, 0, 0);
  rust.iniciar(42, 0, 0);
  assert.ok(tela(js).equals(tela(rust)));
});

test("golpes, fim de jogo e reinício têm a mesma imagem que em Rust", () => {
  assert.equal(carregarArte(js, arte), 1);
  assert.equal(carregarArte(rust, arte), 1);
  let golpes = 0;
  for (const semente of [42, 4000000000]) {
    js.iniciar(semente, 0, 0);
    rust.iniciar(semente, 0, 0);
    let depoisDoFim = 0;
    while (depoisDoFim < 60) {
      const vida = js.vida();
      for (const versao of [js, rust]) {
        versao.atualizar(0);
        versao.animar();
      }
      const golpe = js.vida() !== vida;
      golpes += golpe;
      depoisDoFim += js.estado();
      if (golpe || js.estado() || js.passos() % 50 === 0) {
        assert.ok(tela(js).equals(tela(rust)), `semente ${semente}, passo ${js.passos()}`);
      }
    }
    assert.equal(js.hash_estado(), rust.hash_estado() >>> 0);
  }
  assert.equal(golpes, 20);
});
