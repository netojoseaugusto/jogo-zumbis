# Comparação entre Rust, Blood, JavaScript e C

As quatro versões foram medidas em 2026-12-28, na mesma máquina e na mesma ocasião. Todas
chegam aos mesmos hashes de `vetores/`, então fazem exatamente o mesmo trabalho.

## Resultado

Dez rodadas em ordem sorteada, sem SIMD, no visual sombrio. Tempo em relação a Rust (menor é mais
rápido), com intervalo de 95% entre colchetes:

| Versão | Zumbis | Simulação | Desenho | Quadro inteiro | Passos acima de 16,7 ms |
|---|---|---|---|---|---|
| C | 1.000 | 0,89 [0,86 a 0,91] | 0,98 [0,95 a 1,01] | 0,97 [0,95 a 1,01] | 0,2% |
| C | 10.000 | 0,85 [0,84 a 0,86] | 0,96 [0,93 a 0,99] | 0,94 [0,92 a 0,97] | 30% |
| Rust | 1.000 | 1 | 1 | 1 | menos de 0,1% |
| Rust | 10.000 | 1 | 1 | 1 | 34% |
| Blood | 1.000 | 1,04 [1,02 a 1,08] | 1,08 [1,07 a 1,16] | 1,08 [1,07 a 1,15] | 0,2% |
| Blood | 10.000 | 1,03 [1,01 a 1,04] | 1,09 [1,07 a 1,12] | 1,08 [1,06 a 1,10] | 39% |
| JavaScript | 1.000 | 1,63 [1,61 a 1,68] | 1,70 [1,68 a 1,79] | 1,70 [1,67 a 1,80] | 3% |
| JavaScript | 10.000 | 1,55 [1,53 a 1,58] | 1,71 [1,67 a 1,75] | 1,68 [1,64 a 1,72] | 74% |

- **C** ganhou de Rust na simulação em todas as rodadas. No quadro inteiro, ganhou com 10.000 zumbis
  e empatou com 1.000.
- **Blood** ficou de 3% a 4% atrás de Rust na simulação e cerca de 8% no quadro inteiro.
- **JavaScript** levou cerca de 1,7 vez o tempo de Rust.

A razão é a mediana das dez razões, uma por rodada. O intervalo vem de reamostragem das rodadas e só
cobre a variação nesta máquina. Dados e script em [medicoes/dez-rodadas/](medicoes/dez-rodadas/README.md).

## Primeira medição: duas rodadas

Média das medianas, em ms por passo. É a única com 50.000 zumbis, com quadrados e com SIMD.

| Visual | Zumbis | Medida | C | Rust | Blood | JavaScript | C com SIMD | Rust com SIMD | Blood com SIMD |
|---|---|---|---|---|---|---|---|---|---|
| sombrio | 1.000 | atualizar | 0,245 | 0,265 | 0,275 | 0,443 | 0,242 | 0,265 | 0,275 |
| sombrio | 1.000 | desenhar | 5,97 | 5,90 | 6,67 | 10,43 | 5,19 | 5,21 | 5,46 |
| sombrio | 10.000 | atualizar | 2,33 | 2,70 | 2,73 | 4,12 | 2,32 | 2,58 | 2,74 |
| sombrio | 10.000 | desenhar | 10,87 | 11,81 | 12,59 | 19,01 | 10,26 | 10,27 | 11,71 |
| sombrio | 50.000 | atualizar | 12,87 | 14,41 | 14,87 | 22,30 | 13,10 | 14,46 | 14,81 |
| sombrio | 50.000 | desenhar | 18,79 | 19,70 | 21,40 | 34,59 | 18,50 | 18,59 | 20,60 |
| quadrados | 1.000 | atualizar | 0,225 | 0,250 | 0,255 | 0,407 | 0,223 | 0,250 | 0,255 |
| quadrados | 1.000 | desenhar | 0,120 | 0,165 | 0,140 | 0,470 | 0,122 | 0,138 | 0,140 |
| quadrados | 10.000 | atualizar | 2,27 | 2,59 | 2,74 | 4,23 | 2,26 | 2,61 | 2,70 |
| quadrados | 10.000 | desenhar | 0,297 | 0,333 | 0,375 | 0,795 | 0,282 | 0,232 | 0,340 |
| quadrados | 50.000 | atualizar | 12,78 | 14,19 | 14,56 | 22,48 | 12,77 | 14,38 | 14,68 |
| quadrados | 50.000 | desenhar | 0,893 | 0,915 | 1,150 | 2,178 | 0,805 | 0,573 | 1,038 |

Os arquivos em `web/` são todos sem SIMD. JavaScript não tem SIMD.

## Como foi feita a primeira medição

- Modo de teste da página (`?bench=N&seed=42`): 300 passos de aquecimento e 3.600 medidos.
- Chrome 159 sem janela, Linux, máquina virtual com 4 núcleos (Xeon de 2,1 GHz), uma
  medição por vez, cada uma em um navegador novo. As versões se alternaram, e a ordem mudou
  de uma rodada para a outra.
- Rust 1.100.1, Clang 18.1.3 e Blood 0.0.25. As opções de compilação de cada versão estão
  no README da pasta dela.
- Entre as duas rodadas, a mediana mudou até 5% na maior parte dos casos e até 14% no pior,
  sempre no desenho. Ignore diferenças pequenas no desenho.
- Blood verifica estouro de inteiros; Rust otimizado e C, não. Em Rust, ligar a verificação mudou a
  simulação em cerca de 1%. O peso dentro de Blood não foi medido.
- Os números valem para esta máquina. Em outra, as proporções podem mudar.

## O que as críticas mostraram

Medições extras, em [medicoes/criticas/](medicoes/criticas/README.md):

- **C contra Rust.** A forma de um laço e a conferência de limites, juntas, explicam cerca de 80% da
  vantagem de C na simulação. O resto não foi explicado. Portanto, a vantagem é destas duas versões,
  e não uma prova sobre as linguagens.
- **JavaScript.** As regras pedem contas de 32 bits, que JavaScript precisa imitar. Sem isso, a razão
  na simulação cai de 1,58 para 1,39, mas o hash muda.
- **Travadas.** O p99 varia com o ambiente e não serve para ordenar as versões.

O código das quatro versões foi escrito por uma IA (Claude), e nenhum especialista o otimizou.

Todas as medições, com p99 e máximo, estão em
[medicoes/2026-12-28.jsonl](medicoes/2026-12-28.jsonl). Nesse arquivo, `rust`, `c` e
`blood` são as compilações sem SIMD. O medidor e os arquivos medidos estão em
[medicoes/medidor/](medicoes/medidor/).
