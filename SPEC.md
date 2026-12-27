# Especificação

Este documento basta para reescrever o jogo em outra linguagem com resultado
idêntico, bit a bit. A seção 11 traz os valores para conferir.

## 1. Aritmética

- `f32` é IEEE 754 de 32 bits, com arredondamento para o mais próximo. Todas as
  contas entre `f32` são feitas em `f32`, nunca em 64 bits.
- Faça as operações **na ordem escrita**, da esquerda para a direita entre as de
  mesma precedência: `a / b * c` é `(a / b) * c`.
- Não use fusão de multiplicação e soma (FMA) nem otimizações do tipo *fast-math*.
  Em Go, algumas arquiteturas fundem `x*y + z`; escreva `float32(x*y) + z`.
- `raiz` é a raiz quadrada do IEEE (`sqrt`), que é exata até o arredondamento.
- `piso(v)` é o maior inteiro menor ou igual a `v`, inclusive para negativos.
- `u32` e `u64` dão a volta ao estourar onde isto está indicado.
- Unidades: pixels e passos. Um passo vale 1/60 s. O eixo y cresce para baixo.

## 2. Constantes

| Nome | Valor | Tipo |
|---|---|---|
| VELOCIDADE_JOGADOR | 2.5 | f32, px/passo |
| DIAGONAL | 0.70710677 (bits `0x3f3504f3`) | f32 |
| VIDA_INICIAL | 100 | i32 |
| VELOCIDADE_ZUMBI | 1.5 | f32, px/passo |
| DIAMETRO_ZUMBI | 16 | f32 |
| FORCA_EMPURRAO | 0.25 | f32 |
| EMPURRAO_MAXIMO | 4 | f32, por eixo |
| DISTANCIA_BLOQUEIO | 14 | f32 |
| DISTANCIA_PARADA | 16 | f32 |
| DISTANCIA_CONTATO | 18 | f32 |
| DANO_CONTATO | 10 | i32 |
| PASSOS_INVULNERAVEL | 30 | u32 |
| ALCANCE_ARMA | 320 | f32 |
| PASSOS_RECARGA | 10 | u32 |
| VELOCIDADE_TIRO | 10 | f32, px/passo |
| PASSOS_TIRO | 40 | u32 |
| DISTANCIA_ACERTO | 11 | f32 |
| PONTOS_POR_ZUMBI | 10 | u32 |
| PASSOS_POR_ONDA | 1800 (30 s) | u32 |
| PASSOS_ENTRE_GRUPOS | 30 | u32 |
| MAXIMO_ZUMBIS_JOGO | 5000 | |
| MAXIMO_ZUMBIS_TESTE | 100000 | |
| RAIO_MIN_JOGO, RAIO_MAX_JOGO | 560, 640 | i32 |
| RAIO_MIN_TESTE | 160 | i32 |
| Célula da grade | 16 px, 256 x 256 células | |
| Bits da entrada | cima 1, baixo 2, esquerda 4, direita 8 | u32 |

## 3. Estado

- `modo` (jogo ou teste), `raio_min`, `raio_max`: fixos durante a partida.
- `passos`, `pontos`, `recarga`, `invulneravel`: u32, começam em 0.
- `fim`: 0 ou 1, começa em 0. `vida`: i32, começa em VIDA_INICIAL.
- `x`, `y`: posição do jogador, f32, começa em (0, 0).
- `sorteio`: estado do PCG32, u64.
- `zumbis`: lista ordenada de `{x: f32, y: f32, morto: bool}`.
- `tiros`: lista ordenada de `{x, y, vx, vy: f32, passos: u32}`.

A **ordem das listas importa** e precisa ser preservada exatamente.

## 4. Gerador aleatório (PCG32)

```
MULTIPLICADOR = 6364136223846793005
INCREMENTO    = 109

proximo():                                  # contas em u64, com volta
    antigo  = sorteio
    sorteio = antigo * MULTIPLICADOR + INCREMENTO
    m = ((antigo >> 18) ^ antigo) >> 27     # fica com os 32 bits baixos
    r = antigo >> 59
    devolve m girado r bits para a direita  # rotação de 32 bits

semear(semente):
    sorteio = 0
    proximo()
    sorteio = sorteio + semente
    proximo()

ate(limite):                                # inteiro em 0..limite-1
    devolve (u64(proximo()) * u64(limite)) >> 32
```

Com a semente 42, os seis primeiros valores são `a15c02b7 7b47f409 ba1d3330
83d2f293 bfa4784b cbed606e`.

## 5. Início

`iniciar(semente, modo, quantidade)`:

1. Zere o estado como na seção 3 e chame `semear(semente)`.
2. No modo jogo, `raio_min = 560` e `raio_max = 640`. Não há zumbis.
3. No modo teste, limite `quantidade` a 1..100000. `raio_min = 160` e
   `raio_max = 160 + raiz_inteira(quantidade * 200)`, em que `raiz_inteira` é a
   raiz arredondada para baixo. Acrescente `quantidade` zumbis com `sortear_zumbi`.

```
sortear_zumbi():                            # contas em i32
    lado = 2 * raio_max + 1
    repita:
        dx = ate(lado) - raio_max           # sorteia dx antes de dy
        dy = ate(lado) - raio_max
        d2 = dx*dx + dy*dy
        se raio_min*raio_min <= d2 <= raio_max*raio_max:
            devolve zumbi vivo em (x + f32(dx), y + f32(dy))
```

## 6. Passo

`atualizar(entrada)`: se `fim` for 1, não faça nada. Senão, nesta ordem:

### 6.1 Mover o jogador

```
dx = (1 se direita) - (1 se esquerda)       # f32: -1, 0 ou 1
dy = (1 se baixo) - (1 se cima)
passo = 2.5
se dx != 0 e dy != 0: passo = passo * DIAGONAL
x = x + dx * passo
y = y + dy * passo
```

### 6.2 Criar zumbis (só no modo jogo)

```
se passos % 30 == 0:
    onda = 1 + passos / 1800                # divisão inteira
    repita onda vezes:
        se quantidade de zumbis < 5000: acrescente sortear_zumbi() no final
```

### 6.3 Montar a grade

Com as posições atuais dos zumbis (seção 7). A grade não é refeita no resto do
passo. Os zumbis só se movem na fase 6.7, então ela continua válida até lá.

### 6.4 Atirar

```
se recarga > 0: recarga = recarga - 1
se recarga == 0:
    alvo = mais_proximo(x, y, 320)
    se existe alvo:
        dx = alvo.x - x;  dy = alvo.y - y
        d2 = dx*dx + dy*dy
        se d2 > 0:
            d  = raiz(d2)
            vx = dx / d * 10
            vy = dy / d * 10
        senão: vx = 10, vy = 0
        acrescente tiro {x, y, vx, vy, passos: 40} no final
        recarga = 10
```

Sem alvo, `recarga` fica em 0 e a arma tenta de novo no próximo passo.

### 6.5 Mover os tiros

Para cada tiro, na ordem da lista, inclusive o recém-criado:

```
t.x = t.x + t.vx;  t.y = t.y + t.vy
t.passos = t.passos - 1
alvo = mais_proximo(t.x, t.y, 11)
se existe alvo: alvo.morto = sim; pontos = pontos + 10; remova o tiro
senão, se t.passos == 0: remova o tiro
```

Os tiros restantes mantêm a ordem. Um zumbi morto por um tiro não é encontrado
pelos seguintes.

### 6.6 Causar dano

```
se invulneravel > 0: invulneravel = invulneravel - 1
se invulneravel == 0 e existe mais_proximo(x, y, 18):
    invulneravel = 30
    no modo jogo: vida = vida - 10; se vida <= 0: fim = 1
```

No modo teste a busca e o contador funcionam igual, mas a vida não muda. Mesmo
com `fim = 1`, as fases seguintes deste passo ainda são executadas.

### 6.7 Mover os zumbis

Calcule todas as posições novas a partir das antigas, sem alterá-las, e só então
aplique todas. Os mortos neste passo ainda participam. Para cada zumbi `i`:

```
dx = x - zi.x;  dy = y - zi.y               # em direção ao jogador
d2 = dx*dx + dy*dy
ex = 0;  ey = 0;  bloqueado = não
(cx, cy) = célula de zi
para gy de cy-1 até cy+1:
  para gx de cx-1 até cx+1:
    para cada j na célula (gx, gy), em ordem crescente, com j != i:
        ax = zi.x - zj.x;  ay = zi.y - zj.y
        a2 = ax*ax + ay*ay
        se a2 >= 256: passe ao próximo
        se a2 < 196 e ax*dx + ay*dy < 0: bloqueado = sim
        se a2 > 0:
            a = raiz(a2)
            f = (16 - a) * 0.25 / a
            ex = ex + ax*f;  ey = ey + ay*f
        senão, se i < j: ex = ex - 4
        senão:           ex = ex + 4
limite ex e ey, cada um, ao intervalo -4..4
nx = zi.x + ex;  ny = zi.y + ey
se não bloqueado e d2 >= 256:
    d = raiz(d2)
    nx = nx + dx / d * 1.5
    ny = ny + dy / d * 1.5
```

A ordem de visita dos vizinhos altera o arredondamento das somas. Por isso ela
faz parte da especificação. O limite de -4..4 só é aplicado depois de somar todos.

`bloqueado` significa que há alguém próximo à frente. O zumbi então espera, mas
ainda pode ser empurrado. Sem essa regra, a multidão se comprimiria no centro.

### 6.8 Retirar os mortos

- Modo jogo: remova os mortos, mantendo a ordem dos demais.
- Modo teste: percorra a lista em ordem e substitua cada morto, **na mesma
  posição da lista**, por `sortear_zumbi()`.

### 6.9 Contar o passo

`passos = passos + 1`.

## 7. Grade espacial

A célula de uma posição é `cx = piso(x / 16)`, `cy = piso(y / 16)`, em i32. O
índice na memória dá a volta: `(cy & 255) * 256 + (cx & 255)`, com `&` em
complemento de dois. Assim o mapa não tem limites. Zumbis a 4096 px de distância
podem dividir a mesma célula, mas o teste de distância sempre os descarta.

Cada célula lista os índices dos seus zumbis **em ordem crescente**. A referência
usa ordenação por contagem: um vetor `inicio` com 65537 posições e um vetor
`itens` com um índice por zumbi.

```
mais_proximo(px, py, raio):
    melhor = nenhum;  melhor_d2 = raio * raio
    para cy de piso((py - raio) / 16) até piso((py + raio) / 16):
      para cx de piso((px - raio) / 16) até piso((px + raio) / 16):
        para cada j na célula, que não esteja morto:
            dx = zj.x - px;  dy = zj.y - py
            d2 = dx*dx + dy*dy
            se d2 < melhor_d2, ou (d2 == melhor_d2, existe melhor e j < melhor):
                melhor = j;  melhor_d2 = d2
    devolve melhor
```

A distância precisa ser estritamente menor que o raio. No empate, vence o menor
índice.

## 8. Desenho com quadrados

Este é o desenho simples. O visual sombrio está em [VISUAL.md](VISUAL.md).

Tela de 960 x 540. A câmera usa inteiros: `cam_x = piso(x) - 480` e
`cam_y = piso(y) - 270`. `mod` devolve sempre um valor de 0 a 63.

1. Fundo: o pixel (px, py) é linha se `(px + cam_x) mod 64 == 0` ou
   `(py + cam_y) mod 64 == 0`; senão, é fundo.
2. Zumbis, na ordem da lista: quadrados de 14.
3. Tiros, na ordem da lista: quadrados de 6.
4. Jogador: quadrado de 20.

O quadrado de lado `s` centrado em (qx, qy) começa em
`px = piso(qx) - cam_x - s/2`, `py = piso(qy) - cam_y - s/2`, ocupa `s` pixels em
cada eixo e é recortado nas bordas da tela. Não há transparência.

| Elemento | R, G, B, A (hexadecimal) |
|---|---|
| Fundo | 18 18 20 FF |
| Linha | 26 26 30 FF |
| Zumbi | 40 B0 40 FF |
| Tiro | FF E0 00 FF |
| Jogador | FF FF FF FF |

## 9. Hash do estado

FNV-1a de 32 bits: comece com 2166136261; para cada byte, `h = (h ^ byte) *
16777619`, com volta em u32. Cada campo entra como 4 bytes, do menos para o mais
significativo. Os `f32` entram pelos seus bits. A ordem é:

1. `passos`, `fim`, `vida`, `pontos`, `recarga`, `invulneravel`
2. `x`, `y`
3. `sorteio`: 32 bits baixos, depois 32 bits altos
4. quantidade de zumbis; para cada um, `x`, `y`
5. quantidade de tiros; para cada um, `x`, `y`, `vx`, `vy`, `passos`

## 10. Modo de teste

- URL: `?bench=<zumbis>&seed=<semente>`. A semente padrão é 42. O visual sombrio é
  o padrão; `&visual=quadrados` usa o desenho da seção 8.
- Com o visual sombrio, o tempo de `animar` conta junto com o de `desenhar`.
- `web/entradas.bin` tem 3900 bytes; o byte `n` é a entrada do passo `n`.
- São 300 passos de aquecimento e 3600 medidos. Em cada um, `atualizar` e
  `desenhar` são cronometrados separadamente com `performance.now()`.
- A cópia para o canvas acontece entre lotes de até 50 ms, fora da medição.
- Mediana e p99 usam o posto mais próximo: com `n` valores em ordem crescente, o
  resultado é o de índice `teto(p * n) - 1`, contando a partir de 0.

## 11. Valores de referência

Semente 42 e entradas de `web/entradas.bin`. O hash da tela é o mesmo FNV-1a,
sobre os 2.073.600 bytes do buffer depois de `desenhar()` com quadrados. A tabela também está em
`vetores/vetores.txt`, e `node ferramentas/conferir.mjs port.wasm` a confere.

| Modo | Zumbis | Passos | Hash do estado | Hash da tela | Pontos |
|---|---|---|---|---|---|
| jogo | - | 0 | `2d55eb37` | `e5a77bcd` | 0 |
| jogo | - | 1 | `41cf7036` | `e5a77bcd` | 0 |
| jogo | - | 60 | `41a7965a` | `e5a77bcd` | 0 |
| jogo | - | 600 | `9d86860c` | `f476026d` | 110 |
| jogo | - | 3900 | `c673af77` | `d24e9575` | 1770 |
| teste | 1000 | 0 | `c1004e33` | `9c78ca01` | 0 |
| teste | 1000 | 1 | `f8b71e97` | `021765ed` | 0 |
| teste | 1000 | 60 | `f8484076` | `f4a7c069` | 60 |
| teste | 1000 | 600 | `69262d2f` | `32133925` | 600 |
| teste | 1000 | 3900 | `910a737e` | `97710cb1` | 3900 |
| teste | 10000 | 1 | `dcae970f` | `e1f378ad` | 0 |
| teste | 10000 | 3900 | `32cc6b57` | `81e897fd` | 3900 |
| teste | 50000 | 1 | `f1fd3f5e` | `8eec9a15` | 0 |
| teste | 50000 | 3900 | `a6599c5d` | `d09ef67d` | 3900 |

Se o port divergir, compare os hashes passo a passo com os da referência, a partir
do passo 1 com 1000 zumbis. O primeiro passo diferente costuma apontar a fase errada.
