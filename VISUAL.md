# Especificação do visual sombrio

Complementa o [SPEC.md](SPEC.md), cujas regras de aritmética valem aqui. O visual
só lê a simulação e nunca a altera. Quase tudo é inteiro, então a imagem também é
reproduzível bit a bit: `vetores/vetores_visual.txt` traz os hashes, e
`node ferramentas/conferir.mjs port.wasm` os confere. Esses vetores não passam por
um golpe nem pelo fim de jogo; confira os dois casos a olho.

Convenções: variáveis sem indicação são i32 ou u32; `>>` em negativos preserva o
sinal; `/` entre inteiros descarta a fração (arredonda para zero); `trunca(v)`
converte `f32` em inteiro da mesma forma; `mod` devolve sempre um valor não
negativo. Precedência: `*` e `/`, depois `+` e `-`, depois `>>`, depois `&`.

## 1. Arquivo arte.bin

Gerado em `rust/` por `cargo run --release --example gerar_arte` (cerca de 2 minutos). Um port
**lê o arquivo pronto** e não refaz a geração. Tudo é little-endian, sem espaços:

| Parte | Conteúdo |
|---|---|
| Cabeçalho | `ARTE`, u32 6 (paletas), u32 872 (sprites) |
| Paletas | 6 x 256 cores R, G, B, A |
| Chão | 1024 x 512 pixels R, G, B |
| Sprites | 872 x {u32 primeira linha, i16 ox, i16 oy, i16 largura, i16 altura} |
| Linhas | uma por linha de cada sprite: {u32 pixel, u16 x, u16 quantidade} |
| Pixels | pares {u8 cor, u8 opacidade} |

O total de linhas é `primeira linha + altura` do último sprite. O pixel (0, 0) de um
sprite fica em (ox, oy) em relação ao ponto de apoio. Cada linha guarda só o trecho
visível, que começa na coluna `x`, a partir do par de número `pixel`.

Números dos sprites:

- Zumbi: `(modelo * 16 + dir) * 18 + quadro`, com modelo 0 ou 1.
- Herói: `576 + dir * 18 + quadro`, paleta 4.
- Poças: 864 a 866. Enfeites: 867 a 871. Ambos usam a paleta 5.
- Quadros: 0 a 7 andar, 8 a 11 atacar, 12 a 17 cair. No herói, 8 a 10 são o recuo
  do tiro até a posição parada.
- `dir`: 0 = direita, 4 = baixo, 8 = esquerda, 12 = cima, em passos de 22,5 graus.

## 2. Estado do visual

- `sorteio`: outro PCG32, com semente 0, separado do da simulação.
- `relogio` = 0; `desde_tiro` = 1000; `desde_fim` = 0; `andando` = não.
- `corpos`: um `{x, y, fase: f32, dir, tipo}` por zumbi, na mesma ordem da lista.
- `cadaveres`: lista de `{x, y, dir, tipo, poca, idade}`.
- `gotas`: lista de `{x, y, z, vx, vy, vz: f32}`.
- `heroi`: `{x: 0, y: 0, fase: 0, dir: 4}`.

`iniciar` volta tudo a esses valores. Da simulação, além do estado, usam-se dois
dados do último passo: `mortos`, os índices retirados na fase 6.8 do SPEC (na lista
anterior à retirada, em ordem crescente; vazia depois do fim de jogo), e `mira`, o
par (vx, vy) do último tiro criado.

## 3. Funções auxiliares

```
direcao(dx, dy):                            # f32
    ax = |dx|;  ay = |dy|
    s = 0 se ay < ax * 0.19891237
        1 se ay < ax * 0.6681786
        2 se ay < ax * 1.4966058
        3 se ay < ax * 5.0273395
        4 senão                             # a primeira condição verdadeira
    se dx < 0: s = 8 - s
    se dy < 0: s = (16 - s) & 15
    devolve s

girar(atual, alvo):
    falta = (alvo - atual) & 15
    devolve atual se falta == 0;  (atual + 1) & 15 se falta <= 8;  senão (atual + 15) & 15

novo_corpo(x, y):
    r = proximo()
    devolve {x, y, fase: f32((r >> 8) & 31), dir: direcao(jogo.x - x, jogo.y - y), tipo: r & 7}
```

O modelo do zumbi é `tipo & 1` e sua paleta é `tipo >> 1`.

## 4. animar()

Chamado uma vez depois de cada `atualizar`, nesta ordem:

1. `relogio = relogio + 1`.
2. **Novos.** Seja `r` a quantidade de `mortos` no modo jogo, ou 0 no modo teste.
   Enquanto `corpos` tiver menos de `zumbis + r` elementos, acrescente
   `novo_corpo` do zumbi de índice `tamanho de corpos - r`.
3. **Mortes.** Para cada índice em `mortos`, com `c = corpos[índice]`:
   - se houver 400 cadáveres, remova o primeiro;
   - acrescente o cadáver `{c.x, c.y, c.dir, c.tipo, poca: ate(3), idade: 0}`;
   - `dx = c.x - jogo.x`, `dy = c.y - jogo.y`, `d = máximo(raiz(dx*dx + dy*dy), 1)`;
   - acrescente 10 gotas. `acaso()` é `f32(ate(256)) / 256`, chamado nesta ordem:
     ```
     x = c.x;  y = c.y
     z  = 18 + 14 * acaso()
     vx = dx / d * 1.5 + acaso() * 2.4 - 1.2
     vy = dy / d * 1.5 + acaso() * 2.4 - 1.2
     vz = acaso() * 3
     ```
4. **Retirada.** No modo jogo, remova de `corpos` os índices em `mortos`. No modo
   teste, troque cada um, em ordem, pelo `novo_corpo` do zumbi atual daquele índice.
5. **Zumbis.** Para cada `i`, com corpo `c` e zumbi `z`:
   ```
   se (relogio + i) mod 3 == 0: c.dir = girar(c.dir, direcao(jogo.x - z.x, jogo.y - z.y))
   c.fase = c.fase + máximo(|z.x - c.x|, |z.y - c.y|)
   se c.fase >= 40: c.fase = c.fase - 40
   c.x = z.x;  c.y = z.y
   ```
6. **Cadáveres.** Some 1 à idade de cada um e remova os que chegarem a 900.
7. **Gotas.** `x += vx`, `y += vy`, `z += vz`, depois `vz -= 0.25`. Remova se `z <= 0`.
8. **Herói.** Se o jogo acabou, `desde_fim += 1` e pare aqui. Senão:
   ```
   dx = jogo.x - heroi.x;  dy = jogo.y - heroi.y
   andando = dx != 0 ou dy != 0
   desde_tiro = desde_tiro + 1
   se jogo.recarga == 10: desde_tiro = 0
   se desde_tiro < 30: heroi.dir = girar(heroi.dir, direcao(mira))
   senão, se andando:  heroi.dir = girar(heroi.dir, direcao(dx, dy))
   se andando:
       falta = (direcao(dx, dy) - heroi.dir) & 15
       avanco = raiz(dx*dx + dy*dy)
       heroi.fase = heroi.fase + (52 - avanco se 5 <= falta <= 11, senão avanco)
       se heroi.fase >= 52: heroi.fase = heroi.fase - 52
   heroi.x = jogo.x;  heroi.y = jogo.y
   ```

## 5. desenhar()

`cam_x = piso(x * 1.75) - 480`, `cam_y = piso(y * 1.225) - 270`. O ponto (px, py) do
mapa fica na tela em `(piso(px * 1.75) - cam_x, piso(py * 1.225) - cam_y)`. Tudo é
recortado nas bordas. A ordem é:

1. **Chão.** O pixel (sx, sy) recebe o do chão em
   `((sx + cam_x) mod 1024, (sy + cam_y) mod 512)`.
2. **Enfeites.** Blocos de 192 x 134 px. Para `cy` de `piso((cam_y - 40) / 134)` até
   `piso((cam_y + 580) / 134)` e, dentro, `cx` de `piso((cam_x - 40) / 192)` até
   `piso((cam_x + 1000) / 192)`, com u32 que dá a volta:
   ```
   h = (cx * 0x9E3779B1) ^ (cy * 0x85EBCA77)
   h = (h ^ (h >> 15)) * 0x2C1B3C6D
   h = h ^ (h >> 13)
   tipo = h & 15;  se tipo >= 8: passe ao próximo
   sprite 864 + tipo, paleta 5, opacidade 150 se tipo < 3, senão 256, em
       (cx * 192 + ((h >> 8) & 127) - cam_x,  cy * 134 + ((h >> 16) & 127) - cam_y)
   ```
3. **Poças.** Para cada cadáver: `some = mínimo((900 - idade) * 256 / 128, 256)`,
   `surge = mínimo(idade * 8, 256)`; sprite `864 + poca`, paleta 5, opacidade
   `some * surge >> 8`.
4. **Cadáveres.** Sprite do zumbi no quadro `12 + mínimo(idade / 4, 5)`, opacidade
   `some`.
5. **Personagens**, por linha de tela `sy` crescente. Em cada linha, o herói (em 480,
   270) vem primeiro, depois os zumbis por índice crescente. Só entram zumbis com
   `-90 < sx < 1050` e `-90 <= sy < 630`. Opacidade 256. Quadros:
   - Zumbi: com `dx`, `dy` do jogador até o corpo, se `dx*dx + dy*dy < 34*34`, é
     `8 + (relogio / 8 + tipo) mod 4`; senão, `trunca(fase * 0.2) & 7`.
   - Herói: no fim de jogo, `12 + mínimo(desde_fim / 6, 5)`; andando,
     `trunca(fase * (8 / 52)) & 7`, com a divisão em f32 feita antes; parado,
     `8 + mínimo(desde_tiro / 3, 2)`.
6. **Herói de novo**, com opacidade 120, para não sumir na multidão.
7. **Gotas.** Quadrado de 2 x 2, cor R, G, B `78 10 10` (hexadecimal), com canto em
   `(sx, sy - trunca(z * 1.25))`.
8. **Luz** (seção 6).
9. **Tiros.** Para cada um, na posição (sx, sy): o clarão e depois 12 brilhos.
   ```
   clarão: elipse(sx, sy, 80, 56), e em cada pixel
       f = f * f >> 8
       some r += (r*2 + 10) * f >> 8;  g += (g*5/4 + 4) * f >> 8;  b += b * f >> 10
   para k de 0 a 11:
       atras = f32(k) * 1.6
       bx = sx - trunca(vx * 0.1 * atras * 1.75)
       by = sy - 37 - trunca(vy * 0.1 * atras * 1.225)
       raio = 9 se k == 0, senão 6;  forca = 190 - 15 * k
       elipse(bx, by, raio, raio), e em cada pixel
           v = (f * f >> 8) * forca >> 8
           some r += v;  g += v * 5 / 8;  b += v * v >> 10
   ```
   No clarão, os três acréscimos usam a cor anterior do pixel. Toda soma de cor para
   em 255.
10. **Globo de vida**, só no modo jogo (seção 7).

`elipse(x, y, rx, ry)` visita os pixels de `x - rx` a `x + rx` e de `y - ry` a
`y + ry`, inclusive, com `dx = (px - x) * 256 / rx`, `dy = (py - y) * 256 / ry` e
`d2 = (dx*dx + dy*dy) >> 8`. Só vale se `d2 < 256`, e então `f = 256 - d2`.

**Mistura de sprites.** Se a opacidade `o` do pixel não for 0:
`a = (o + (o >> 7)) * opacidade >> 8`. Cada canal vira
`(fundo * (256 - a) + cor * a) >> 8`. O canal A do buffer é sempre 255.

## 6. Luz

O mapa é calculado uma vez. Para o pixel (px, py), em f32:

```
dx = (px - 480) / 480;  dy = (py - 258) / 336
d2 = dx*dx + dy*dy
t = 1 / (1 + d2 * 5.5)
t = t * raiz(t)
lr = trunca(mínimo((1.62 * t + 0.30) * 128, 255))
lg = trunca(mínimo((1.34 * t + 0.32) * 128, 255))
lb = trunca(mínimo((1.02 * t + 0.42) * 128, 255))
```

`frio` é 100 no modo jogo quando `invulneravel > 22` ou o jogo acabou; senão, 128.
Cada pixel vira, com limite de 255:
`r = r * lr >> 7`, `g = g * lg * frio >> 14`, `b = b * lb * frio >> 14`.

## 7. Globo de vida

Centro (64, 474). `nivel = 474 + 40 - 80 * máximo(vida, 0) / 100`. Para cada pixel com
`dx`, `dy` a partir do centro e `d2 = dx*dx + dy*dy <= 46*46`:

```
se d2 > 1600:                               # aro
    v = limita(74 - (dx + dy) * 3 / 4, 18, 150)
    cor = (v, v * 3 / 4, v * 5 / 8)
senão:
    t = (px + relogio / 4) & 15
    onda = (t se t < 8, senão 15 - t) / 3
    e = 1600 - d2
    se py + onda >= nivel: cor = (60 + e/11, 4 + e/110, 6 + e/90)
    senão:                 cor = (14 + e/110, 10 + e/160, 12 + e/140)
    reflexo = máximo(260 - (dx+14)*(dx+14) - (dy+16)*(dy+16), 0) / 3
    some reflexo aos três canais, com limite de 255
```
