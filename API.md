# API do WASM

O módulo não importa nada e exporta sua memória (`memory`) e as funções abaixo.
Todos os parâmetros e retornos são inteiros de 32 bits. Um port que exporte os
mesmos nomes funciona com o mesmo `index.html`, sem alterações: basta trocar
`web/jogo.wasm`. Sem as três funções opcionais, a página usa o desenho com
quadrados.

| Função | Descrição |
|---|---|
| `iniciar(semente, modo, quantidade)` | Começa uma partida e descarta a anterior. `modo` 0 = jogo (ignora `quantidade`); outro valor = teste, com `quantidade` limitada a 1..100000. |
| `atualizar(entrada)` | Avança um passo de 1/60 s. Não faz nada depois do fim de jogo. |
| `desenhar()` | Redesenha o buffer inteiro. Não altera a simulação. |
| `ponteiro_buffer() -> ponteiro` | Endereço do buffer em `memory`: 960 x 540 pixels, 4 bytes cada (R, G, B, A), linha a linha a partir do topo, 2.073.600 bytes. |
| `vida() -> i32` | Vida do jogador, de 100 a 0. |
| `pontuacao() -> u32` | Pontos: 10 por zumbi. |
| `estado() -> u32` | 0 = jogando; 1 = fim de jogo. |
| `passos() -> u32` | Passos já executados. Tempo em segundos = passos / 60. |
| `onda() -> u32` | Onda atual, a partir de 1. |
| `quantidade_zumbis() -> u32` | Zumbis vivos. |
| `reservar_arte(bytes) -> ponteiro` | Opcional. Reserva espaço para o JavaScript copiar o `arte.bin`. |
| `usar_arte() -> u32` | Opcional. Lê a arte copiada e liga o visual sombrio. Devolve 1 se deu certo; senão 0, e o desenho segue com quadrados. Chame antes de `iniciar`. |
| `animar()` | Opcional. Avança as animações do visual sombrio. Chame uma vez depois de cada `atualizar`, mesmo após o fim de jogo. |
| `hash_estado() -> u32` | Hash do estado completo (seção 9 do SPEC.md). |

A versão em JavaScript não é um WASM, mas `javascript/src/api.js` exporta as mesmas
funções e um objeto `memory` equivalente.

## Entrada

`entrada` é a soma dos bits das direções pressionadas:

| Bit | Direção |
|---|---|
| 1 | cima |
| 2 | baixo |
| 4 | esquerda |
| 8 | direita |

Direções opostas se anulam. Os outros bits são ignorados.

## Cuidados em JavaScript

- O WASM devolve `u32` como número com sinal. Use `valor >>> 0` no hash e na
  pontuação.
- `iniciar`, `atualizar`, `animar` e `reservar_arte` podem fazer a memória crescer, o que invalida as vistas
  antigas. Crie o `Uint8ClampedArray` de novo a cada quadro.
- O endereço do buffer não muda durante a vida do módulo.

## Uso mínimo

```js
const bytes = await (await fetch("jogo.wasm")).arrayBuffer();
const { instance } = await WebAssembly.instantiate(bytes);
const wasm = instance.exports;

wasm.iniciar(42, 0, 0);
wasm.atualizar(8); // um passo para a direita
wasm.desenhar();
const pixels = new Uint8ClampedArray(
  wasm.memory.buffer, wasm.ponteiro_buffer(), 960 * 540 * 4);
ctx.putImageData(new ImageData(pixels, 960, 540), 0, 0);
```
