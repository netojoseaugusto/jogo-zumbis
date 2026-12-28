import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import test from "node:test";
import { Pcg32 } from "../src/aleatorio.js";
import { Grade, celula, indice } from "../src/grade.js";
import {
  ALCANCE_ARMA, DIAMETRO_ZUMBI, DIREITA, DISTANCIA_ACERTO, DISTANCIA_CONTATO, Jogo,
  MODO_JOGO, MODO_TESTE, VIDA_INICIAL, Zumbis, empurrao, examinarVizinhos,
} from "../src/simulacao.js";

const f32 = Math.fround;
const entradas = readFileSync(new URL("../../web/entradas.bin", import.meta.url));

function executar(semente, modo, quantidade, passos) {
  const jogo = new Jogo(semente, modo, quantidade);
  for (let i = 0; i < passos; i++) jogo.atualizar(entradas[i]);
  return jogo;
}

function distancia2(ax, ay, bx, by) {
  const dx = f32(ax - bx), dy = f32(ay - by);
  return f32(f32(dx * dx) + f32(dy * dy));
}

test("PCG32 confere com a referência oficial", () => {
  const g = new Pcg32(42);
  assert.deepEqual(Array.from({ length: 6 }, () => g.proximo()),
    [0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e]);
});

test("PCG32 confere com contas em BigInt", () => {
  const M = 6364136223846793005n, VOLTA = (1n << 64n) - 1n;
  const g = new Pcg32(0xffffffff);
  let estado = (BigInt(g.alto) << 32n) | BigInt(g.baixo);
  for (let i = 0; i < 100000; i++) {
    const antigo = estado;
    estado = (antigo * M + 109n) & VOLTA;
    const m = Number((((antigo >> 18n) ^ antigo) >> 27n) & 0xffffffffn);
    const r = Number(antigo >> 59n);
    assert.equal(g.proximo(), ((m >>> r) | (m << (-r & 31))) >>> 0);
    assert.equal((BigInt(g.alto) << 32n) | BigInt(g.baixo), estado);
  }
});

test("mesma semente e entradas dão o mesmo hash", () => {
  for (const [modo, quantidade] of [[MODO_JOGO, 0], [MODO_TESTE, 1000]]) {
    const a = new Jogo(42, modo, quantidade), b = new Jogo(42, modo, quantidade);
    for (const entrada of entradas) {
      a.atualizar(entrada);
      b.atualizar(entrada);
      assert.equal(a.hash(), b.hash(), `divergiu no passo ${a.passos}`);
    }
  }
});

test("semente e entradas influenciam o hash", () => {
  const base = executar(42, MODO_TESTE, 100, 600).hash();
  assert.notEqual(base, executar(43, MODO_TESTE, 100, 600).hash());
  const parado = new Jogo(42, MODO_TESTE, 100);
  for (let i = 0; i < 600; i++) parado.atualizar(0);
  assert.notEqual(base, parado.hash());
});

/**
 * Cenário pequeno e denso, com coordenadas negativas, posições repetidas,
 * empates e grupos separados por exatamente uma volta da grade (4096 px).
 */
function cenario(g) {
  const quantidade = 1 + g.ate(80);
  const zumbis = new Zumbis(quantidade);
  zumbis.quantidade = quantidade;
  for (let i = 0; i < quantidade; i++) {
    const volta = [0, 0, 0, 4096, -4096][g.ate(5)];
    const fracao = [0, 0.5, 0.3][g.ate(3)];
    zumbis.x[i] = g.ate(120) - 60 + volta + fracao;
    zumbis.y[i] = g.ate(120) - 60;
    zumbis.morto[i] = g.ate(10) === 0 ? 1 : 0;
  }
  const grade = new Grade(quantidade);
  grade.montar(zumbis);
  return { zumbis, grade };
}

function maisProximoForcaBruta(zumbis, x, y, raio) {
  let melhor = -1, melhorD2 = f32(raio * raio);
  for (let i = 0; i < zumbis.quantidade; i++) {
    const d2 = distancia2(zumbis.x[i], zumbis.y[i], x, y);
    if (!zumbis.morto[i] && d2 < melhorD2) {
      melhor = i;
      melhorD2 = d2;
    }
  }
  return melhor;
}

test("a grade acha o mesmo alvo que a força bruta", () => {
  const g = new Pcg32(7);
  let achados = 0;
  for (let n = 0; n < 3000; n++) {
    const { zumbis, grade } = cenario(g);
    const x = g.ate(160) - 80, y = g.ate(160) - 80;
    for (const raio of [DISTANCIA_ACERTO, DISTANCIA_CONTATO, 60, ALCANCE_ARMA]) {
      const esperado = maisProximoForcaBruta(zumbis, x, y, raio);
      assert.equal(grade.maisProximo(zumbis, x, y, raio), esperado);
      achados += esperado >= 0;
    }
  }
  assert.ok(achados > 3000, `cenários vazios demais: ${achados}`);
});

test("a grade acha as mesmas colisões que a força bruta", () => {
  const g = new Pcg32(11);
  let total = 0;
  for (let n = 0; n < 3000; n++) {
    const { zumbis, grade } = cenario(g);
    const { x, y, quantidade } = zumbis;
    const sobrepostos = (i, j) => i !== j
      && distancia2(x[i], y[i], x[j], y[j]) < DIAMETRO_ZUMBI * DIAMETRO_ZUMBI;
    for (let i = 0; i < quantidade; i++) {
      const esperado = [], obtido = [];
      for (let j = 0; j < quantidade; j++) if (sobrepostos(i, j)) esperado.push(j);
      const cx = celula(x[i]), cy = celula(y[i]);
      for (let gy = cy - 1; gy <= cy + 1; gy++) {
        for (let gx = cx - 1; gx <= cx + 1; gx++) {
          const c = indice(gx, gy);
          for (let k = grade.inicio[c]; k < grade.inicio[c + 1]; k++) {
            if (sobrepostos(i, grade.itens[k])) obtido.push(grade.itens[k]);
          }
        }
      }
      obtido.sort((a, b) => a - b);
      assert.deepEqual(obtido, esperado);
      // Sem vizinho sobreposto não pode haver empurrão.
      if (esperado.length === 0) {
        assert.equal(examinarVizinhos(grade, zumbis, i, 1, 0), false);
        assert.ok(empurrao[0] === 0 && empurrao[1] === 0);
      }
      total += esperado.length;
    }
  }
  assert.ok(total > 3000, `cenários sem colisões: ${total}`);
});

test("zumbis na mesma posição se separam", () => {
  const jogo = new Jogo(1, MODO_TESTE, 2);
  const { x, y } = jogo.zumbis;
  x.fill(1000);
  y.fill(0);
  for (let i = 0; i < 60; i++) jogo.atualizar(0);
  assert.ok(Math.hypot(x[0] - x[1], y[0] - y[1]) > 12);
});

test("10.000 zumbis continuam válidos após 3.600 passos", () => {
  const jogo = executar(42, MODO_TESTE, 10000, 3600);
  const { x, y, morto, quantidade } = jogo.zumbis;
  assert.equal(jogo.passos, 3600);
  assert.equal(quantidade, 10000);
  assert.equal(jogo.vida, VIDA_INICIAL);
  // O mesmo limite dos testes em Rust. NaN também reprova, pois a comparação é falsa.
  const limite = 160 + 1414 + 1000;
  for (let i = 0; i < quantidade; i++) {
    assert.ok(Math.abs(x[i] - jogo.x) < limite && Math.abs(y[i] - jogo.y) < limite);
    assert.equal(morto[i], 0);
  }
  // A multidão não se comprime: no máximo alguns zumbis por célula de 16 px.
  const { inicio } = jogo.grade;
  jogo.grade.montar(jogo.zumbis);
  for (let c = 0; c < 256 * 256; c++) assert.ok(inicio[c + 1] - inicio[c] <= 8);
});

test("jogador parado perde e o estado congela", () => {
  const jogo = new Jogo(42, MODO_JOGO, 0);
  while (!jogo.fim) {
    jogo.atualizar(0);
    assert.ok(jogo.passos < 60 * 60 * 10, "o jogo não termina");
  }
  assert.equal(jogo.vida, 0);
  const hash = jogo.hash();
  jogo.atualizar(DIREITA);
  assert.equal(jogo.hash(), hash);
});

test("web/javascript está igual a src (rode javascript/compilar.sh)", () => {
  const src = new URL("../src/", import.meta.url);
  const copia = new URL("../../web/javascript/", import.meta.url);
  assert.deepEqual(readdirSync(copia).sort(), readdirSync(src).sort());
  for (const nome of readdirSync(src)) {
    assert.equal(readFileSync(new URL(nome, copia), "utf8"), readFileSync(new URL(nome, src), "utf8"));
  }
});
