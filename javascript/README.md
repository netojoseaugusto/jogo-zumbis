# Zumbis em JavaScript

Versão em JavaScript puro do jogo de zumbis, sem WebAssembly e sem bibliotecas. Segue o
[SPEC.md](../SPEC.md), o [VISUAL.md](../VISUAL.md) e a [API.md](../API.md), e chega aos
mesmos hashes da versão em Rust, na simulação e na imagem.

## Jogar

Não há o que compilar. O script só copia `src/` para a pasta servida ao navegador;
rode-o depois de mudar o código.

```sh
javascript/compilar.sh  # copia os módulos para web/javascript/
python3 servidor.py     # abra http://localhost:8080/?versao=javascript
```

## Testar

Requer Node 22 ou mais novo.

```sh
(cd javascript && npm test)                             # testes
node ferramentas/conferir.mjs javascript/src/api.js     # hashes de referência
```

Os vetores de referência não passam por golpes nem pelo fim de jogo. Nesses casos, os
testes comparam a tela inteira com a do `web/jogo.wasm`.

## Desempenho

`http://localhost:8080/?versao=javascript&bench=10000&seed=42` mede como na versão em Rust.

Tempos em ms por passo, de uma execução para cada linha, com semente 42. Rust e
JavaScript foram medidos um depois do outro, na mesma máquina: Chrome 159 sem janela,
Linux, máquina virtual com 4 núcleos. Diferenças de poucos por cento podem ser ruído.

| Visual | Zumbis | Medida | Rust: mediana | p99 | máximo | JavaScript: mediana | p99 | máximo | JS / Rust |
|---|---|---|---|---|---|---|---|---|---|
| sombrio | 1.000 | atualizar | 0,280 | 0,370 | 1,025 | 0,385 | 0,655 | 1,135 | 1,4x |
| sombrio | 1.000 | desenhar | 6,475 | 13,870 | 15,245 | 9,630 | 20,680 | 25,790 | 1,5x |
| sombrio | 10.000 | atualizar | 2,330 | 3,270 | 9,190 | 3,510 | 5,525 | 6,720 | 1,5x |
| sombrio | 10.000 | desenhar | 11,705 | 28,210 | 31,590 | 17,550 | 50,710 | 58,555 | 1,5x |
| sombrio | 50.000 | atualizar | 12,135 | 17,690 | 35,890 | 18,700 | 36,245 | 49,800 | 1,5x |
| sombrio | 50.000 | desenhar | 16,870 | 31,780 | 33,370 | 29,910 | 64,550 | 70,890 | 1,8x |
| quadrados | 1.000 | atualizar | 0,215 | 0,345 | 1,005 | 0,335 | 0,605 | 0,865 | 1,6x |
| quadrados | 1.000 | desenhar | 0,105 | 0,260 | 1,045 | 0,255 | 0,455 | 0,825 | 2,4x |
| quadrados | 10.000 | atualizar | 2,585 | 3,295 | 5,525 | 3,445 | 5,310 | 7,150 | 1,3x |
| quadrados | 10.000 | desenhar | 0,350 | 0,640 | 1,560 | 0,555 | 1,185 | 1,775 | 1,6x |
| quadrados | 50.000 | atualizar | 11,915 | 17,875 | 22,075 | 18,435 | 24,375 | 26,470 | 1,5x |
| quadrados | 50.000 | desenhar | 0,950 | 1,830 | 3,740 | 1,955 | 2,875 | 3,250 | 2,1x |

Blood, medido em seguida com 10.000 zumbis (medianas): 2,350 para atualizar e 11,525 para
desenhar no visual sombrio; 2,245 e 0,300 com quadrados.

Tamanho do programa, em bytes: 43.265 em JavaScript (seis módulos, com comentários, sem
minificar) e 45.909 no `.wasm` de Rust. O segundo é código compilado, então os números
não medem a mesma coisa.

Ao comparar, considere:

- **SIMD.** JavaScript não tem instruções vetoriais, e a compilação padrão de Rust não as
  liga. As duas estão em condições iguais. Blood as liga por padrão.
- **Compilação durante a execução.** O navegador otimiza o JavaScript enquanto ele roda. Os
  300 passos de aquecimento ficam fora da medida, mas otimizações tardias podem entrar.
- **Coletor de lixo.** As pausas do coletor podem contar no p99 e no máximo.
- **Dados.** As listas de zumbis são organizadas de outro modo (veja abaixo).

## Como o código difere da versão em Rust

- **Contas em 32 bits.** Os números de JavaScript têm 64 bits. Para dar o mesmo
  resultado, cada conta entre `f32` passa por `Math.fround`.
- **PCG32 em duas metades.** Não há inteiro rápido de 64 bits, então o estado do gerador
  fica em dois números de 32 bits.
- **Listas.** Zumbis e corpos usam um vetor tipado por campo, com capacidade fixa. Em Rust
  são vetores de estruturas. Tiros, cadáveres e gotas são objetos comuns, então há
  trabalho para o coletor de lixo.
- **Memória.** `api.js` imita `memory.buffer` e os ponteiros do WASM, para que a página, o
  modo de teste e o conferidor funcionem sem tratar esta versão de outro jeito.

| Arquivo | Conteúdo |
|---|---|
| `src/simulacao.js` | Estado, regras e hash |
| `src/grade.js` | Grade espacial |
| `src/aleatorio.js` | PCG32 |
| `src/desenho.js` | Desenho com quadrados |
| `src/visual.js` | Visual sombrio |
| `src/api.js` | Funções exportadas |
| `tests/` | Testes |
