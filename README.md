# Zumbis

Jogo 2D no estilo *survivors*, em Rust puro compilado para WebAssembly. É a versão
de referência para as outras: Blood, JavaScript e C.

**[Jogue no navegador](https://netojoseaugusto.github.io/jogo-zumbis/)**

![Captura do jogo](tela.png)

- [SPEC.md](SPEC.md): regras completas, para portar sem ler o código Rust.
- [VISUAL.md](VISUAL.md): o visual sombrio e o formato do arquivo de arte.
- [API.md](API.md): funções exportadas pelo WASM.
- [COMPARACAO.md](COMPARACAO.md): desempenho das quatro versões, medidas juntas.
- [blood/README.md](blood/README.md): versão em Blood. Para jogar, abra
  `http://localhost:8080/?versao=blood`.
- [javascript/README.md](javascript/README.md): versão em JavaScript puro, sem WASM. Para
  jogar, abra `http://localhost:8080/?versao=javascript`.
- [c/README.md](c/README.md): versão em C. Para jogar, abra
  `http://localhost:8080/?versao=c`.

## Preparar

Requer Rust 1.85 ou mais novo (via `rustup`) e Python 3 para o servidor local.
O Node só é necessário para conferir um `.wasm` pela linha de comando.

```sh
rustup target add wasm32-unknown-unknown
```

## Compilar e jogar

```sh
rust/compilar.sh        # gera web/jogo.wasm
python3 servidor.py    # abra http://localhost:8080/
```

Para jogar no celular, na mesma rede, rode `python3 servidor.py 8080 0.0.0.0` e abra
`http://<IP do computador>:8080/`.

| Ação | Controle |
|---|---|
| Mover | WASD, setas ou arrastar o dedo |
| Atirar | automático, no zumbi mais próximo |
| Recomeçar | R, ou o botão no fim de jogo |

`http://localhost:8080/?seed=42` fixa a semente da partida, e
`?visual=quadrados` usa o desenho simples.

## Medir o desempenho

Abra `http://localhost:8080/?bench=10000&seed=42` e espere o resultado em JSON.
Acrescente `&visual=quadrados` para medir o desenho simples.
Mantenha a aba visível, porque o navegador pausa abas em segundo plano. Use o
`servidor.py`: ele isola a página, o que melhora a resolução do relógio de 100 µs
para 5 µs no Chrome. O campo `resolucao_relogio_ms` mostra o valor obtido.

### Resultados da referência

Tempos em ms por passo, de uma execução para cada linha, com semente 42.
Ambiente: Chrome 159 sem janela (*headless*), Linux, máquina virtual com 4 núcleos
Intel Xeon de 2,10 GHz. `jogo.wasm` tem 45.909 bytes e `arte.bin`, 8.721.816.

| Visual | Zumbis | atualizar: mediana | p99 | máximo | desenhar: mediana | p99 | máximo | Hash |
|---|---|---|---|---|---|---|---|---|
| sombrio | 1.000 | 0,250 | 0,395 | 0,580 | 5,590 | 10,865 | 12,730 | `910a737e` |
| sombrio | 10.000 | 2,470 | 3,380 | 6,255 | 11,375 | 21,960 | 29,610 | `32cc6b57` |
| sombrio | 50.000 | 12,775 | 16,055 | 21,100 | 18,745 | 29,915 | 36,890 | `a6599c5d` |
| quadrados | 1.000 | 0,240 | 0,320 | 1,320 | 0,135 | 0,225 | 0,505 | `910a737e` |
| quadrados | 10.000 | 2,555 | 3,245 | 3,975 | 0,330 | 0,500 | 0,735 | `32cc6b57` |
| quadrados | 50.000 | 13,580 | 15,360 | 18,580 | 1,040 | 1,540 | 1,990 | `a6599c5d` |

Para comparar linguagens, meça todas na mesma máquina e no mesmo navegador. Os
hashes precisam ser iguais; se não forem, os ports não fizeram o mesmo trabalho.

## Testar

```sh
(cd rust && cargo test)             # testes nativos, cerca de 1 minuto
node ferramentas/conferir.mjs       # confere web/jogo.wasm com as tabelas de vetores/
node ferramentas/conferir.mjs port.wasm   # confere o .wasm de um port
node ferramentas/conferir.mjs javascript/src/api.js   # confere a versão em JavaScript
```

## Organização

A raiz tem o que é comum a todas as linguagens. Cada versão fica em sua própria pasta.

| Caminho | Conteúdo |
|---|---|
| `web/index.html` | Carrega o WASM, lê a entrada, mostra a tela e os textos |
| `web/teste.js` | Modo de teste |
| `web/jogo.wasm` | Versão em Rust, já compilada |
| `web/jogo-blood.wasm` | Versão em Blood, já compilada |
| `web/javascript/` | Versão em JavaScript, copiada de `javascript/src/` |
| `web/jogo-c.wasm` | Versão em C, já compilada |
| `web/entradas.bin` | Entradas gravadas, um byte por passo |
| `web/arte.bin` | Sprites, chão e paletas, já gerados |
| `vetores/` | Hashes de referência |
| `ferramentas/` | Conferência de `.wasm` e o script que gerou `entradas.bin` |
| `rust/src/simulacao.rs` | Estado, regras e hash |
| `rust/src/grade.rs` | Grade espacial |
| `rust/src/aleatorio.rs` | PCG32 |
| `rust/src/desenho.rs` | Desenho com quadrados |
| `rust/src/visual.rs` | Visual sombrio |
| `rust/src/api.rs` | Funções exportadas |
| `rust/examples/gerar_arte.rs` | Modelos 3D em código que geram `arte.bin` |
| `rust/tests/` | Testes |
| `blood/` | Versão em Blood |
| `javascript/` | Versão em JavaScript |
| `c/` | Versão em C |
| `site/` | Site que explica a comparação e deixa jogar as quatro versões |

As entradas gravadas foram geradas por script (`ferramentas/gerar_entradas.py`),
não por uma pessoa jogando.

Toda a arte é própria e gerada por código. Para mudá-la, edite `gerar_arte.rs` e rode em `rust/`
`cargo run --release --example gerar_arte` (cerca de 2 minutos em 4 núcleos). Isso
muda os hashes de `vetores/vetores_visual.txt`; regrave-os com
`node ferramentas/conferir.mjs --gerar`.

## Licença

[MIT](LICENSE).
