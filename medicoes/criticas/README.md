# Críticas testadas em 2026-12-28

Medições extras para testar críticas à comparação. Mesmo tipo de máquina virtual de
[COMPARACAO.md](../../COMPARACAO.md), 10.000 zumbis, semente 42, um navegador novo por medição e ordem
sorteada em cada bloco. São um teste à parte: não misture com a tabela principal.

- `simulacao.jsonl`: 9 blocos, 10 variantes, desenho com quadrados, 900 passos medidos.
- `sombrio.jsonl`: 3 blocos, 5 variantes, visual sombrio, 3.600 passos medidos.
- `a` e `d` são os tempos, em ms, de `atualizar` e de `animar` mais `desenhar`, passo a passo.

Simulação em relação a Rust: mediana das razões por bloco e intervalo de 95% por reamostragem.

| Variante | Razão | Intervalo | O que muda |
|---|---|---|---|
| `c` | 0,83 | 0,82 a 0,84 | versão em C |
| `r-laco` | 0,93 | 0,89 a 0,96 | Rust com o laço de vizinhos em passos constantes (`laco.diff`) |
| `r-semcheca` | 0,86 | 0,85 a 1,04 | o mesmo laço, sem conferir limites nele (`semcheca.diff`) |
| `r-l18` | 1,00 | 0,98 a 1,01 | Rust 1.81, com LLVM 18 (`l18.diff`) |
| `r-ovf` | 1,01 | 0,97 a 1,03 | Rust com `-C overflow-checks=on` |
| `blood` | 1,03 | 1,01 a 1,04 | versão em Blood, sem SIMD |
| `javascript` | 1,58 | 1,54 a 1,62 | versão em JavaScript |
| `js-f64` | 1,39 | 1,33 a 1,60 | JavaScript sem `Math.fround` |
| `c-memset` | 0,85 | 0,82 a 0,88 | C com `memset` ao limpar a grade (`memset.diff`) |

Todas chegam ao mesmo hash, menos `js-f64`, que muda a precisão das contas. Dois blocos de
`r-semcheca` e dois de `js-f64` rodaram inteiros mais devagar, por interferência do ambiente. Usando
o menor tempo de cada passo entre os blocos, as razões ficam em 0,87 e 1,32.

Porcentagem dos 3.600 passos em que simulação mais desenho passaram de 16,7 ms, no visual sombrio:
C de 30% a 39%, Rust de 33% a 37%, Blood de 37% a 41%, JavaScript de 74% a 75%.

O p99 não serve para ordenar as versões: ele troca de ordem entre os blocos, porque trechos de
alguns segundos ficam mais lentos em qualquer versão. A causa não foi identificada.

```sh
python3 medicoes/criticas/analisar.py medicoes/criticas/simulacao.jsonl rust.wasm
```
