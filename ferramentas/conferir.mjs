// Confere um .wasm (deste projeto ou de um port) com as tabelas de vetores/, pela API.
// Também aceita um módulo .js que exporte a mesma API.
// Uso: node ferramentas/conferir.mjs [arquivo.wasm | api.js]
// Com --gerar, regrava as tabelas em vez de conferir.
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const raiz = new URL("..", import.meta.url);
const argumentos = process.argv.slice(2);
const gerar = argumentos.includes("--gerar");
const arquivo = argumentos.find((a) => a !== "--gerar") ?? new URL("web/jogo.wasm", raiz);
const entradas = readFileSync(new URL("web/entradas.bin", raiz));
const wasm = String(arquivo).endsWith(".js")
  ? await import(pathToFileURL(resolve(arquivo)))
  : (await WebAssembly.instantiate(readFileSync(arquivo))).instance.exports;

const hex = (v) => (v >>> 0).toString(16).padStart(8, "0");

function hashDaTela() {
  wasm.desenhar();
  let h = 2166136261;
  for (const b of new Uint8Array(wasm.memory.buffer, wasm.ponteiro_buffer(), 960 * 540 * 4)) {
    h = Math.imul(h ^ b, 16777619);
  }
  return hex(h);
}

let falhas = 0;
function conferir(nome, animar, medir) {
  const tabela = new URL(`vetores/${nome}`, raiz);
  let atual = "", saida = "";
  for (const linha of readFileSync(tabela, "utf8").trim().split("\n")) {
    if (linha.startsWith("#")) {
      saida += linha + "\n";
      continue;
    }
    const [modo, quantidade, passos, ...esperado] = linha.split(/\s+/);
    if (atual !== modo + " " + quantidade) {
      atual = modo + " " + quantidade;
      wasm.iniciar(42, Number(modo), Number(quantidade));
    }
    while (wasm.passos() < Number(passos)) {
      wasm.atualizar(entradas[wasm.passos()]);
      if (animar) wasm.animar();
    }
    const obtido = medir();
    saida += `${modo} ${quantidade} ${passos} ${obtido}\n`;
    if (gerar) continue;
    const certo = obtido === esperado.join(" ");
    falhas += !certo;
    console.log(`${certo ? "ok   " : "FALHA"} ${modo} ${quantidade} ${passos} ${obtido}`);
  }
  if (gerar) writeFileSync(tabela, saida);
}

console.log("Simulação e quadrados");
conferir("vetores.txt", false,
  () => `${hex(wasm.hash_estado())} ${hashDaTela()} ${wasm.pontuacao() >>> 0}`);

if (wasm.usar_arte) {
  console.log("Visual sombrio");
  const arte = readFileSync(new URL("web/arte.bin", raiz));
  const destino = wasm.reservar_arte(arte.length);
  new Uint8Array(wasm.memory.buffer, destino, arte.length).set(arte);
  if (wasm.usar_arte() !== 1) throw new Error("arte.bin recusado");
  conferir("vetores_visual.txt", true, hashDaTela);
} else {
  console.log("Este .wasm não tem o visual sombrio (falta usar_arte).");
}
process.exit(falhas ? 1 : 0);
