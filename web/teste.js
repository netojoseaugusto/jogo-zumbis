// Modo de teste: ?bench=10000&seed=42
const AQUECIMENTO = 300, MEDIDOS = 3600;

// Posto mais próximo: o menor valor com pelo menos a fração p das amostras até ele.
function resumir(amostras) {
  const v = Float64Array.from(amostras).sort();
  const posto = (p) => Number(v[Math.ceil(p * v.length) - 1].toFixed(4));
  return { mediana: posto(0.5), p99: posto(0.99), maximo: posto(1) };
}

// Menor diferença observável do relógio, para saber o que dá para medir.
function resolucaoRelogio() {
  let menor = Infinity;
  for (let i = 0; i < 50; i++) {
    const a = performance.now();
    let b = a;
    while (b === a) b = performance.now();
    menor = Math.min(menor, b - a);
  }
  return Number(menor.toFixed(4));
}

// Bytes do .wasm ou, em JavaScript, a soma dos módulos que a página carregou.
async function tamanhoDoPrograma(arquivo) {
  if (!arquivo.endsWith(".js")) return (await (await fetch(arquivo)).arrayBuffer()).byteLength;
  const pasta = new URL(".", new URL(arquivo, location.href)).href;
  return performance.getEntriesByType("resource")
    .filter((r) => r.name.startsWith(pasta))
    .reduce((soma, r) => soma + r.decodedBodySize, 0);
}

export async function testar(wasm, versao, arquivo, visual, mostrar, textos, painel) {
  const url = new URLSearchParams(location.search);
  const zumbis = Number(url.get("bench")) >>> 0;
  const semente = Number(url.get("seed") ?? 42) >>> 0;
  const resposta = await fetch("entradas.bin");
  const entradas = new Uint8Array(await resposta.arrayBuffer());
  const total = AQUECIMENTO + MEDIDOS;
  if (!resposta.ok || entradas.length < total) throw new Error("entradas.bin inválido");
  const tamanho = await tamanhoDoPrograma(arquivo);

  const atualizar = new Float64Array(MEDIDOS), desenhar = new Float64Array(MEDIDOS);
  wasm.iniciar(semente, 1, zumbis);
  let passo = 0;
  while (passo < total) {
    // Lotes de até 50 ms; entre eles o navegador pinta a tela, fora da medição.
    const fimLote = performance.now() + 50;
    while (passo < total && performance.now() < fimLote) {
      const t0 = performance.now();
      wasm.atualizar(entradas[passo]);
      const t1 = performance.now();
      // As animações existem só para o desenho, então contam no tempo dele.
      if (visual === "sombrio") wasm.animar();
      wasm.desenhar();
      const t2 = performance.now();
      if (passo >= AQUECIMENTO) {
        atualizar[passo - AQUECIMENTO] = t1 - t0;
        desenhar[passo - AQUECIMENTO] = t2 - t1;
      }
      passo++;
    }
    mostrar();
    textos.textContent = `Teste com ${wasm.quantidade_zumbis()} zumbis: passo ${passo} de ${total}`;
    await new Promise(requestAnimationFrame);
  }

  const resultado = {
    versao,
    zumbis: wasm.quantidade_zumbis(),
    semente,
    visual,
    passos_aquecimento: AQUECIMENTO,
    passos_medidos: MEDIDOS,
    atualizar_ms: resumir(atualizar),
    desenhar_ms: resumir(desenhar),
    hash: (wasm.hash_estado() >>> 0).toString(16).padStart(8, "0"),
    pontuacao: wasm.pontuacao() >>> 0,
    programa_bytes: tamanho,
    resolucao_relogio_ms: resolucaoRelogio(),
    navegador: navigator.userAgent,
  };
  const json = JSON.stringify(resultado, null, 2);
  painel.innerHTML = "<h1>Resultado</h1><pre></pre><button>Copiar JSON</button>";
  painel.querySelector("pre").textContent = json;
  const botao = painel.querySelector("button");
  botao.onclick = async () => {
    try {
      await navigator.clipboard.writeText(json);
      botao.textContent = "Copiado";
    } catch {
      // Sem permissão de área de transferência: deixa o texto selecionado.
      getSelection().selectAllChildren(painel.querySelector("pre"));
      botao.textContent = "Texto selecionado: copie com Ctrl+C";
    }
  };
  painel.hidden = false;
}
