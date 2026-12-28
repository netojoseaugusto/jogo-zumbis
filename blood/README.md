# Zumbis em Blood

Versão em [Blood](https://github.com/anomalyco/blood) do jogo de zumbis. Segue o
[SPEC.md](../SPEC.md), o [VISUAL.md](../VISUAL.md) e a [API.md](../API.md), e chega aos
mesmos hashes da versão em Rust, na simulação e na imagem. Todo o código é Blood, sem
pacotes além da biblioteca padrão.

## Compilar e jogar

Requer Blood 0.0.25, Clang 16 ou mais novo e `wasm-ld` (pacote `lld`). A linguagem é
*pre-alpha* e muda sem manter compatibilidade, por isso a versão está fixada em
`package.blood`. Instruções de instalação: <https://github.com/anomalyco/blood>.

```sh
blood/compilar.sh       # gera web/jogo-blood.wasm
python3 servidor.py     # abra http://localhost:8080/?versao=blood
```

## Testar

```sh
(cd blood && blood test --release)                      # testes nativos
node ferramentas/conferir.mjs web/jogo-blood.wasm       # hashes de referência
```

## Desempenho

`http://localhost:8080/?versao=blood&bench=10000&seed=42` mede como na versão em Rust.

Medianas em ms por passo, de uma execução para cada valor, com semente 42. As quatro
compilações foram medidas em sequência na mesma máquina: Chrome 159 sem janela, Linux,
máquina virtual com 4 núcleos. Diferenças de poucos por cento podem ser ruído.

| Visual | Zumbis | Medida | Rust | Blood | Rust com SIMD | Blood sem SIMD |
|---|---|---|---|---|---|---|
| sombrio | 1.000 | atualizar | 0,280 | 0,280 | 0,280 | 0,285 |
| sombrio | 1.000 | desenhar | 6,640 | 6,145 | 5,750 | 7,390 |
| sombrio | 10.000 | atualizar | 2,745 | 2,675 | 2,685 | 2,705 |
| sombrio | 10.000 | desenhar | 12,615 | 12,975 | 11,615 | 14,340 |
| sombrio | 50.000 | atualizar | 14,745 | 14,685 | 14,780 | 14,865 |
| sombrio | 50.000 | desenhar | 21,760 | 23,355 | 20,740 | 24,645 |
| quadrados | 1.000 | atualizar | 0,255 | 0,255 | 0,250 | 0,255 |
| quadrados | 1.000 | desenhar | 0,160 | 0,145 | 0,135 | 0,145 |
| quadrados | 10.000 | atualizar | 2,660 | 2,615 | 2,620 | 2,645 |
| quadrados | 10.000 | desenhar | 0,365 | 0,375 | 0,285 | 0,415 |
| quadrados | 50.000 | atualizar | 14,940 | 14,755 | 14,655 | 14,610 |
| quadrados | 50.000 | desenhar | 1,135 | 1,315 | 0,810 | 1,440 |

Tamanho do `.wasm`, em bytes: Rust 45.909, Blood 64.823, Rust com SIMD 46.461, Blood
sem SIMD 66.650.

Desde então, `compilar.sh` desliga o SIMD, para `web/jogo-blood.wasm` ficar em condições iguais às
de Rust e C. Na tabela, a coluna "Blood" ainda é a compilação com SIMD. As diferenças são duas:

- **SIMD.** Blood liga as instruções vetoriais do WASM por padrão; Rust, não. Para
  comparar em condições iguais, use Rust com Blood sem SIMD, ou Rust com SIMD com Blood.
  Elas foram compiladas com `BLOOD_CPU=no-simd128` e
  `RUSTFLAGS="-C target-feature=+simd128"`.
- **Estouro de inteiros.** Blood verifica as contas e interrompe o programa se uma delas
  estourar. Rust otimizado não verifica. Não medi quanto isso pesa.

## Diferenças em relação à versão em Rust

- **Sem variáveis globais.** Blood não tem estado global mutável, e a API não recebe a
  partida como parâmetro. A partida fica numa caixa de `std.hot`, e o identificador dela
  fica no endereço 16 da memória, no fundo da pilha. Isso depende de o ligador pôr a pilha
  no começo da memória, como faz a versão 0.0.25. É o único acesso direto à memória
  (`std.Unsafe`).
- **Endereço dos vetores.** A biblioteca não oferece uma função pública para isso. O
  endereço vem de uma função exportada em C que devolve o ponteiro recebido. Por isso o
  `.wasm` exporta também `zumbis_endereco`, além de algumas funções internas da linguagem.

| Arquivo | Conteúdo |
|---|---|
| `src/simulacao.blood` | Estado, regras e hash |
| `src/grade.blood` | Grade espacial |
| `src/aleatorio.blood` | PCG32 |
| `src/desenho.blood` | Desenho com quadrados |
| `src/visual.blood` | Visual sombrio |
| `src/api.blood` | Funções exportadas |
| `tests/simulacao_tests.blood` | Testes nativos |
