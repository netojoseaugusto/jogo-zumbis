# Zumbis em C

Versão em C11 do jogo de zumbis. Segue o [SPEC.md](../SPEC.md), o
[VISUAL.md](../VISUAL.md) e a [API.md](../API.md), e chega aos mesmos hashes da versão em
Rust, na simulação e na imagem. Não usa Emscripten nem a biblioteca padrão de C.

## Compilar e jogar

Requer Clang com suporte a WebAssembly e `wasm-ld` (no Ubuntu, `clang` e `lld`). Usei a
versão 18.

```sh
c/compilar.sh           # gera web/jogo-c.wasm
python3 servidor.py     # abra http://localhost:8080/?versao=c
```

## Testar

```sh
c/testar.sh                                         # testes nativos, com GCC ou Clang
node ferramentas/conferir.mjs web/jogo-c.wasm       # hashes de referência
```

Os testes nativos rodam com os verificadores de memória e de comportamento indefinido
(`-fsanitize=address,undefined`), porque C não confere os índices dos vetores sozinho.

## Desempenho

`http://localhost:8080/?versao=c&bench=10000&seed=42` mede como na versão em Rust.

Medianas em ms por passo, com semente 42. As quatro compilações foram medidas em
sequência na mesma máquina: Chrome 159 sem janela, Linux, máquina virtual com 4 núcleos.
Os valores de 1.000 e 10.000 zumbis são a média de duas execuções; os de 50.000, de uma só.
Entre duas execuções iguais, a mediana variou até 13%, então ignore diferenças pequenas no
desenho.

| Visual | Zumbis | Medida | Rust | C | Rust com SIMD | C com SIMD |
|---|---|---|---|---|---|---|
| sombrio | 1.000 | atualizar | 0,225 | 0,203 | 0,220 | 0,193 |
| sombrio | 1.000 | desenhar | 4,943 | 4,970 | 4,468 | 4,388 |
| sombrio | 10.000 | atualizar | 2,195 | 1,870 | 2,228 | 1,873 |
| sombrio | 10.000 | desenhar | 9,438 | 9,278 | 9,705 | 8,963 |
| sombrio | 50.000 | atualizar | 12,005 | 10,410 | 12,165 | 10,485 |
| sombrio | 50.000 | desenhar | 16,520 | 16,070 | 16,540 | 15,795 |
| quadrados | 1.000 | atualizar | 0,200 | 0,170 | 0,200 | 0,170 |
| quadrados | 1.000 | desenhar | 0,098 | 0,095 | 0,083 | 0,080 |
| quadrados | 10.000 | atualizar | 2,130 | 1,808 | 2,128 | 1,810 |
| quadrados | 10.000 | desenhar | 0,255 | 0,245 | 0,170 | 0,220 |
| quadrados | 50.000 | atualizar | 11,945 | 10,330 | 11,900 | 10,340 |
| quadrados | 50.000 | desenhar | 0,760 | 0,735 | 0,485 | 0,700 |

Tamanho do `.wasm`, em bytes: Rust 45.909, C 18.089, Rust com SIMD 46.461, C com SIMD
21.589.

- **Simulação:** C foi de 10% a 16% mais rápido em todas as linhas. Conferir os índices dos
  vetores explica só parte disso: tirar essa conferência do laço dos vizinhos em Rust
  rendeu cerca de 2% com 10.000 zumbis. Um teste posterior, em [medicoes/criticas/](../medicoes/criticas/README.md),
  mudou também a forma do laço e explicou cerca de 80% da vantagem. Os compiladores também
  diferem: Clang 18 usa LLVM 18, e Rust 1.100 usa LLVM 23.
- **Desenho:** empate no visual sombrio, dentro da variação. Nos quadrados, Rust com SIMD
  é o mais rápido a partir de 10.000 zumbis.
- **SIMD** vem desligado por padrão nas duas linguagens. Para ligar: `c/compilar.sh
  -msimd128` e `RUSTFLAGS="-C target-feature=+simd128" rust/compilar.sh`. As outras
  extensões que Rust liga por padrão estão ligadas também em C.
- Estas medições são de outra máquina que as de `blood/README.md`; não compare as duas
  tabelas diretamente.

## Diferenças em relação à versão em Rust

- **Memória fixa.** Todas as listas têm um máximo conhecido, então a partida inteira fica
  em memória estática. Só o `arte.bin` pede memória durante a execução, e os sprites são
  lidos direto do arquivo, sem cópia.
- **Limites dos vetores.** Rust confere os índices durante a execução; C não. Por isso
  `visual.c` valida todo o `arte.bin` ao carregá-lo.
- **Antes de `iniciar`.** A página sempre chama `iniciar` primeiro. Em Rust, uma partida
  já existe antes disso; em C, o estado começa zerado, com vida 0.

| Arquivo | Conteúdo |
|---|---|
| `src/simulacao.c` | Estado, regras e hash |
| `src/grade.c` | Grade espacial |
| `src/aleatorio.h` | PCG32 |
| `src/matematica.h` | Raiz, piso, mínimos e máximos |
| `src/desenho.c` | Desenho com quadrados |
| `src/visual.c` | Visual sombrio |
| `src/api.c` | Funções exportadas |
| `tests/testes.c` | Testes nativos |
