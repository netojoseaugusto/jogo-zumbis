// Visual sombrio: cena com câmera inclinada, montada com os sprites de arte.bin.
//
// Só lê a simulação, nunca a altera. Usa inteiros na mistura de cores e contas
// de 32 bits sem funções trigonométricas, então a imagem é reproduzível bit a bit.

import { Pcg32 } from "./aleatorio.js";
import { ALTURA, LARGURA, mod } from "./desenho.js";
import { MODO_JOGO, PASSOS_RECARGA, VIDA_INICIAL } from "./simulacao.js";

const f32 = Math.fround;

const ZOOM_X = 1.75;
const ZOOM_Y = f32(1.225);
const CHAO_L = 1024;
const CHAO_A = 512;

const DIRECOES = 16;
const QUADROS = 18;
const Q_ATAQUE = 8;
const Q_QUEDA = 12;
const HEROI = 2 * DIRECOES * QUADROS;
const POCAS = 3 * DIRECOES * QUADROS;
const ENFEITES = POCAS + 3;
const TOTAL_SPRITES = ENFEITES + 5;
const PALETA_HEROI = 4;
const PALETA_ENFEITE = 5;
const TOTAL_PALETAS = 6;

/** Distância percorrida em um ciclo de caminhada. */
const CICLO_ZUMBI = 40;
const CICLO_HEROI = 52;
const QUADROS_POR_PX_ZUMBI = f32(8 / CICLO_ZUMBI);
const QUADROS_POR_PX_HEROI = f32(8 / CICLO_HEROI);
const DISTANCIA_ATAQUE = 34;
const PASSOS_POR_QUADRO_QUEDA = 4;
const DURACAO_CORPO = 900;
const PASSOS_SUMINDO = 128;
const MAXIMO_CORPOS = 400;
const GOTAS_POR_MORTE = 10;
/** Altura do tiro na tela, acima do ponto no chão. */
const ALTURA_TIRO = 37;
/** Bloco do mapa em que cada enfeite é sorteado, em pixels da tela. */
const BLOCO_X = 192;
const BLOCO_Y = 134;
/** Quanto um personagem pode passar da borda e ainda aparecer. */
const FOLGA = 90;

const OPACO = 0xff000000 | 0;
const COR_GOTA = 0xff101078 | 0;

/** Lê o arquivo (um ArrayBuffer); devolve null se o formato não conferir. */
export function lerArte(arquivo) {
  try {
    return lerPartes(arquivo);
  } catch (erro) {
    // Ler além do fim do arquivo lança RangeError.
    if (erro instanceof RangeError) return null;
    throw erro;
  }
}

function lerPartes(arquivo) {
  const b = new DataView(arquivo);
  const u32 = (p) => b.getUint32(p, true);
  const i16 = (p) => b.getInt16(p, true);
  if (u32(0) !== 0x45545241 /* "ARTE" */ || u32(4) !== TOTAL_PALETAS || u32(8) !== TOTAL_SPRITES) {
    return null;
  }
  let p = 12;
  const paletas = new Int32Array(TOTAL_PALETAS * 256);
  for (let i = 0; i < paletas.length; i++, p += 4) paletas[i] = u32(p);
  const chao = new Int32Array(CHAO_L * CHAO_A);
  for (let i = 0; i < chao.length; i++, p += 3) {
    chao[i] = OPACO | b.getUint8(p + 2) << 16 | b.getUint8(p + 1) << 8 | b.getUint8(p);
  }
  const sprites = [];
  for (let i = 0; i < TOTAL_SPRITES; i++, p += 12) {
    sprites.push({
      /** Posição da primeira linha na tabela de linhas. */
      linha: u32(p),
      ox: i16(p + 4),
      oy: i16(p + 6),
      largura: i16(p + 8),
      altura: i16(p + 10),
    });
  }
  // Trecho visível de cada linha dos sprites, um vetor por campo.
  const ultimo = sprites[TOTAL_SPRITES - 1];
  const total = ultimo.linha + ultimo.altura;
  if (total === 0 || p + total * 8 > arquivo.byteLength) return null;
  const linhaPixel = new Int32Array(total);
  const linhaX = new Int32Array(total);
  const linhaQuantidade = new Int32Array(total);
  for (let i = 0; i < total; i++, p += 8) {
    linhaPixel[i] = u32(p);
    linhaX[i] = i16(p + 4);
    linhaQuantidade[i] = i16(p + 6);
  }
  /** Dois bytes por pixel: índice de cor e opacidade. */
  const pixels = new Uint8Array(arquivo, p);
  if ((linhaPixel[total - 1] + linhaQuantidade[total - 1]) * 2 !== pixels.length) return null;
  return { paletas, chao, sprites, linhaPixel, linhaX, linhaQuantidade, pixels };
}

// Tangentes de 11,25, 33,75, 56,25 e 78,75 graus.
const TANGENTE_1 = f32(0.19891237);
const TANGENTE_2 = f32(0.6681786);
const TANGENTE_3 = f32(1.4966058);
const TANGENTE_4 = f32(5.0273395);

/** Direção de 0 a 15, em sentido horário na tela, a partir da direita. */
export function direcao(dx, dy) {
  const ax = Math.abs(dx), ay = Math.abs(dy);
  let s = 4;
  if (ay < f32(ax * TANGENTE_1)) s = 0;
  else if (ay < f32(ax * TANGENTE_2)) s = 1;
  else if (ay < f32(ax * TANGENTE_3)) s = 2;
  else if (ay < f32(ax * TANGENTE_4)) s = 3;
  if (dx < 0) s = 8 - s;
  if (dy < 0) s = (16 - s) & 15;
  return s;
}

/** Gira um passo de `atual` para `alvo` pelo lado mais curto. */
export function girar(atual, alvo) {
  const falta = (alvo - atual) & 15;
  if (falta === 0) return atual;
  return (falta <= 8 ? atual + 1 : atual + 15) & 15;
}

/** Aparência dos zumbis, nas mesmas posições da lista da simulação. */
class Corpos {
  constructor(capacidade) {
    this.quantidade = 0;
    this.x = new Float32Array(capacidade);
    this.y = new Float32Array(capacidade);
    this.fase = new Float32Array(capacidade);
    this.dir = new Uint8Array(capacidade);
    /** Dois modelos vezes quatro paletas. */
    this.tipo = new Uint8Array(capacidade);
  }

  copiar(de, para) {
    this.x[para] = this.x[de];
    this.y[para] = this.y[de];
    this.fase[para] = this.fase[de];
    this.dir[para] = this.dir[de];
    this.tipo[para] = this.tipo[de];
  }
}

export class Visual {
  constructor(arte, jogo) {
    this.arte = arte;
    /** Fator de luz por pixel e canal (4 bytes por pixel); 128 = cor original. */
    this.luz = mapaDeLuz();
    /** Ordenação por linha da tela: primeiro de cada linha. */
    this.primeiro = new Int32Array(ALTURA + 2 * FOLGA);
    this.camX = 0;
    this.camY = 0;
    this.reiniciar(jogo);
  }

  /** Chamado a cada `iniciar`. */
  reiniciar(jogo) {
    this.sorteio = new Pcg32(0);
    this.relogio = 0;
    this.corpos = new Corpos(jogo.capacidade);
    /** Próximo de cada um na mesma linha da tela; o último lugar é do herói. */
    this.proximo = new Int32Array(jogo.capacidade + 1);
    this.cadaveres = [];
    this.gotas = [];
    this.heroi = { x: 0, y: 0, fase: 0, dir: 4 };
    this.heroiAndando = false;
    this.desdeTiro = 1000;
    this.desdeFim = 0;
  }

  /** Põe na posição `i` um corpo novo para o zumbi de índice `iz`. */
  #novoCorpo(jogo, i, iz) {
    const { corpos } = this;
    const x = jogo.zumbis.x[iz], y = jogo.zumbis.y[iz];
    const sorteado = this.sorteio.proximo();
    corpos.x[i] = x;
    corpos.y[i] = y;
    corpos.fase[i] = (sorteado >>> 8) & 31;
    corpos.dir[i] = direcao(f32(jogo.x - x), f32(jogo.y - y));
    corpos.tipo[i] = sorteado & 7;
  }

  /** Avança as animações. Deve ser chamado uma vez depois de cada passo. */
  animar(jogo) {
    this.relogio++;
    this.#acompanharLista(jogo);
    this.#animarZumbis(jogo);

    const { cadaveres, gotas } = this;
    let mantidos = 0;
    for (const c of cadaveres) {
      c.idade++;
      if (c.idade < DURACAO_CORPO) cadaveres[mantidos++] = c;
    }
    cadaveres.length = mantidos;
    mantidos = 0;
    for (const g of gotas) {
      g.x = f32(g.x + g.vx);
      g.y = f32(g.y + g.vy);
      g.z = f32(g.z + g.vz);
      g.vz = f32(g.vz - 0.25);
      if (g.z > 0) gotas[mantidos++] = g;
    }
    gotas.length = mantidos;
    this.#animarHeroi(jogo);
  }

  #animarZumbis(jogo) {
    const { x, y, fase, dir, quantidade } = this.corpos;
    const zx = jogo.zumbis.x, zy = jogo.zumbis.y;
    const jx = f32(jogo.x), jy = f32(jogo.y);
    const { relogio } = this;
    for (let i = 0; i < quantidade; i++) {
      const nx = zx[i], ny = zy[i];
      if ((relogio + i) % 3 === 0) {
        dir[i] = girar(dir[i], direcao(f32(jx - nx), f32(jy - ny)));
      }
      // As pernas acompanham o quanto ele realmente se moveu.
      const andou = Math.max(Math.abs(f32(nx - x[i])), Math.abs(f32(ny - y[i])));
      let f = f32(fase[i] + andou);
      if (f >= CICLO_ZUMBI) f = f32(f - CICLO_ZUMBI);
      fase[i] = f;
      x[i] = nx;
      y[i] = ny;
    }
  }

  /** Repete na lista de corpos as mesmas entradas e saídas da simulação. */
  #acompanharLista(jogo) {
    const { corpos } = this;
    const { mortos } = jogo;
    const retirados = jogo.modo === MODO_JOGO ? mortos.length : 0;
    // Os novos entram no fim, antes da retirada dos mortos. Quem é novo
    // nasce longe dos tiros, então nunca morre no mesmo passo.
    const total = jogo.zumbis.quantidade + retirados;
    while (corpos.quantidade < total) {
      this.#novoCorpo(jogo, corpos.quantidade, corpos.quantidade - retirados);
      corpos.quantidade++;
    }
    if (mortos.length === 0) return;
    for (const i of mortos) this.#matar(jogo, i);
    if (jogo.modo !== MODO_JOGO) {
      for (const i of mortos) this.#novoCorpo(jogo, i, i);
      return;
    }
    let mantidos = mortos[0], k = 0;
    for (let i = mortos[0]; i < total; i++) {
      if (i === mortos[k]) k++;
      else corpos.copiar(i, mantidos++);
    }
    corpos.quantidade = mantidos;
  }

  #matar(jogo, i) {
    const { corpos, cadaveres, gotas, sorteio } = this;
    const x = corpos.x[i], y = corpos.y[i];
    if (cadaveres.length === MAXIMO_CORPOS) cadaveres.shift();
    const poca = sorteio.ate(3);
    cadaveres.push({ x, y, dir: corpos.dir[i], tipo: corpos.tipo[i], poca, idade: 0 });
    // O sangue espirra para longe do jogador.
    const dx = f32(x - jogo.x), dy = f32(y - jogo.y);
    const d = Math.max(f32(Math.sqrt(f32(f32(dx * dx) + f32(dy * dy)))), 1);
    const acaso = () => sorteio.ate(256) / 256;
    const espirrar = (v) =>
      f32(f32(f32(f32(v / d) * 1.5) + f32(acaso() * f32(2.4))) - f32(1.2));
    for (let n = 0; n < GOTAS_POR_MORTE; n++) {
      // Os campos são avaliados nesta ordem, que é a ordem dos sorteios.
      gotas.push({
        x,
        y,
        z: f32(18 + f32(14 * acaso())),
        vx: espirrar(dx),
        vy: espirrar(dy),
        vz: f32(acaso() * 3),
      });
    }
  }

  #animarHeroi(jogo) {
    const h = this.heroi;
    if (jogo.fim) {
      this.desdeFim++;
      return;
    }
    const dx = f32(jogo.x - h.x), dy = f32(jogo.y - h.y);
    this.heroiAndando = dx !== 0 || dy !== 0;
    this.desdeTiro++;
    if (jogo.recarga === PASSOS_RECARGA) this.desdeTiro = 0;
    // Mira no alvo enquanto atira; sem alvo, olha para onde anda.
    if (this.desdeTiro < 30) h.dir = girar(h.dir, direcao(jogo.miraX, jogo.miraY));
    else if (this.heroiAndando) h.dir = girar(h.dir, direcao(dx, dy));
    if (this.heroiAndando) {
      // Andar de costas para a mira inverte a caminhada.
      const falta = (direcao(dx, dy) - h.dir) & 15;
      const avanco = f32(Math.sqrt(f32(f32(dx * dx) + f32(dy * dy))));
      h.fase = f32(h.fase + (falta >= 5 && falta <= 11 ? f32(CICLO_HEROI - avanco) : avanco));
      if (h.fase >= CICLO_HEROI) h.fase = f32(h.fase - CICLO_HEROI);
    }
    h.x = jogo.x;
    h.y = jogo.y;
  }

  /** Coluna da tela de um ponto do mapa. */
  #telaX(x) {
    return (Math.floor(f32(x * ZOOM_X)) - this.camX) | 0;
  }

  /** Linha da tela de um ponto do mapa. */
  #telaY(y) {
    return (Math.floor(f32(y * ZOOM_Y)) - this.camY) | 0;
  }

  desenhar(jogo, buffer) {
    this.camX = Math.floor(f32(jogo.x * ZOOM_X)) - LARGURA / 2;
    this.camY = Math.floor(f32(jogo.y * ZOOM_Y)) - ALTURA / 2;

    this.#desenharChao(buffer);
    for (const c of this.cadaveres) {
      // A poça cresce em opacidade enquanto o corpo cai.
      const surge = Math.min(c.idade * 8, 256);
      this.#sprite(buffer, POCAS + c.poca, PALETA_ENFEITE, this.#telaX(c.x), this.#telaY(c.y),
        opacidadeCadaver(c) * surge >> 8);
    }
    for (const c of this.cadaveres) {
      const quadro = Q_QUEDA + Math.min(c.idade / PASSOS_POR_QUADRO_QUEDA | 0, 5);
      this.#spriteZumbi(buffer, c.tipo, c.dir, quadro, this.#telaX(c.x), this.#telaY(c.y),
        opacidadeCadaver(c));
    }
    this.#desenharPersonagens(jogo, buffer);
    // Reaparece translúcido por cima de todos, para não sumir na multidão.
    this.#desenharHeroi(jogo, buffer, 120);
    for (const g of this.gotas) {
      const altura = f32(g.z * 1.25) | 0;
      retangulo(buffer, this.#telaX(g.x), this.#telaY(g.y) - altura, 2, 2, COR_GOTA);
    }
    this.#iluminar(jogo, buffer);
    for (const t of jogo.tiros) {
      const x = this.#telaX(t.x), y = this.#telaY(t.y);
      clarao(buffer, x, y);
      // Rastro: pontos de luz cada vez mais fracos atrás do virote.
      for (let k = 0; k < 12; k++) {
        const atras = f32(k * f32(1.6));
        const px = x - (f32(f32(f32(t.vx * f32(0.1)) * atras) * ZOOM_X) | 0);
        const py = y - ALTURA_TIRO - (f32(f32(f32(t.vy * f32(0.1)) * atras) * ZOOM_Y) | 0);
        brilho(buffer, px, py, k === 0 ? 9 : 6, 190 - k * 15);
      }
    }
    if (jogo.modo === MODO_JOGO) globoDeVida(buffer, jogo.vida, this.relogio);
  }

  #desenharChao(buffer) {
    const { chao } = this.arte;
    const { camX, camY } = this;
    const inicio = mod(camX, CHAO_L);
    const primeira = Math.min(LARGURA, CHAO_L - inicio);
    for (let y = 0; y < ALTURA; y++) {
      const destino = y * LARGURA;
      const origem = mod(y + camY, CHAO_A) * CHAO_L;
      buffer.set(chao.subarray(origem + inicio, origem + inicio + primeira), destino);
      if (primeira < LARGURA) {
        buffer.set(chao.subarray(origem, origem + LARGURA - primeira), destino + primeira);
      }
    }
    // Enfeites espalhados: cada bloco do mapa sorteia o seu, sempre igual.
    const cx0 = Math.floor((camX - 40) / BLOCO_X), cx1 = Math.floor((camX + LARGURA + 40) / BLOCO_X);
    const cy0 = Math.floor((camY - 40) / BLOCO_Y), cy1 = Math.floor((camY + ALTURA + 40) / BLOCO_Y);
    for (let cy = cy0; cy <= cy1; cy++) {
      for (let cx = cx0; cx <= cx1; cx++) {
        let h = Math.imul(cx, 0x9e3779b1) ^ Math.imul(cy, 0x85ebca77);
        h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d);
        h ^= h >>> 13;
        const tipo = h & 15;
        if (tipo >= 8) continue;
        const x = cx * BLOCO_X + ((h >>> 8) & 127) - camX;
        const y = cy * BLOCO_Y + ((h >>> 16) & 127) - camY;
        this.#sprite(buffer, POCAS + tipo, PALETA_ENFEITE, x, y, tipo < 3 ? 150 : 256);
      }
    }
  }

  /** Desenha de cima para baixo na tela, para que os da frente cubram os outros. */
  #desenharPersonagens(jogo, buffer) {
    const { primeiro, proximo, corpos, relogio } = this;
    const { x, y, fase, dir, tipo, quantidade } = corpos;
    const jx = f32(jogo.x), jy = f32(jogo.y);
    primeiro.fill(-1);
    // Do último para o primeiro: cada linha fica em ordem crescente de índice.
    // O herói entra por último e fica atrás dos zumbis da mesma linha.
    for (let i = quantidade - 1; i >= 0; i--) {
      const sx = this.#telaX(x[i]), sy = this.#telaY(y[i]);
      if (sx > -FOLGA && sx < LARGURA + FOLGA && sy >= -FOLGA && sy < ALTURA + FOLGA) {
        proximo[i] = primeiro[sy + FOLGA];
        primeiro[sy + FOLGA] = i;
      }
    }
    const heroi = quantidade;
    proximo[heroi] = primeiro[ALTURA / 2 + FOLGA];
    primeiro[ALTURA / 2 + FOLGA] = heroi;

    for (let linha = 0; linha < primeiro.length; linha++) {
      for (let i = primeiro[linha]; i !== -1; i = proximo[i]) {
        if (i === heroi) {
          this.#desenharHeroi(jogo, buffer, 256);
          continue;
        }
        const dx = f32(x[i] - jx), dy = f32(y[i] - jy);
        const perto = f32(f32(dx * dx) + f32(dy * dy)) < DISTANCIA_ATAQUE * DISTANCIA_ATAQUE;
        const quadro = perto
          ? Q_ATAQUE + (((relogio >>> 3) + tipo[i]) & 3)
          : f32(fase[i] * QUADROS_POR_PX_ZUMBI) & 7;
        this.#spriteZumbi(buffer, tipo[i], dir[i], quadro, this.#telaX(x[i]), linha - FOLGA, 256);
      }
    }
  }

  #desenharHeroi(jogo, buffer, opacidade) {
    let quadro;
    if (jogo.fim) quadro = Q_QUEDA + Math.min(this.desdeFim / 6 | 0, 5);
    else if (this.heroiAndando) quadro = f32(this.heroi.fase * QUADROS_POR_PX_HEROI) & 7;
    else quadro = Q_ATAQUE + Math.min(this.desdeTiro / 3 | 0, 2);
    const sprite = HEROI + this.heroi.dir * QUADROS + quadro;
    this.#sprite(buffer, sprite, PALETA_HEROI, LARGURA / 2, ALTURA / 2, opacidade);
  }

  #spriteZumbi(buffer, tipo, dir, quadro, x, y, opacidade) {
    const sprite = ((tipo & 1) * DIRECOES + dir) * QUADROS + quadro;
    this.#sprite(buffer, sprite, tipo >> 1, x, y, opacidade);
  }

  /** Copia um sprite com o ponto de apoio em (x, y). `opacidade` vai de 0 a 256. */
  #sprite(buffer, qual, paleta, x, y, opacidade) {
    const { paletas, sprites, linhaPixel, linhaX, linhaQuantidade, pixels } = this.arte;
    const s = sprites[qual];
    const cores = paleta * 256;
    const esquerda = x + s.ox, topo = y + s.oy;
    if (esquerda >= LARGURA || esquerda + s.largura <= 0) return;
    const y1 = Math.min(topo + s.altura, ALTURA);
    for (let py = Math.max(topo, 0); py < y1; py++) {
      const l = s.linha + py - topo;
      const inicio = esquerda + linhaX[l];
      const x0 = Math.max(inicio, 0);
      const x1 = Math.min(inicio + linhaQuantidade[l], LARGURA);
      const fim = py * LARGURA + x1;
      let origem = (linhaPixel[l] + x0 - inicio) * 2;
      for (let p = py * LARGURA + x0; p < fim; p++, origem += 2) {
        const o = pixels[origem + 1];
        if (o !== 0) {
          // 0..255 vira 0..256 para que opaco cubra por completo.
          const a = (o + (o >> 7)) * opacidade >> 8;
          buffer[p] = misturar(buffer[p], paletas[cores + pixels[origem]], a);
        }
      }
    }
  }

  #iluminar(jogo, buffer) {
    const { luz } = this;
    // Nos primeiros instantes depois de um golpe, a cena fica avermelhada.
    const ferido = jogo.modo === MODO_JOGO && (jogo.invulneravel > 22 || jogo.fim);
    const frio = ferido ? 100 : 128;
    for (let i = 0, l = 0; i < buffer.length; i++, l += 4) {
      const p = buffer[i];
      const r = Math.min((p & 255) * luz[l] >> 7, 255);
      const g = Math.min((p >> 8 & 255) * luz[l + 1] * frio >> 14, 255);
      const b = Math.min((p >> 16 & 255) * luz[l + 2] * frio >> 14, 255);
      buffer[i] = OPACO | b << 16 | g << 8 | r;
    }
  }
}

/** Um cadáver fica opaco até começar a sumir. */
function opacidadeCadaver(c) {
  return Math.min((DURACAO_CORPO - c.idade) * 256 / PASSOS_SUMINDO | 0, 256);
}

/** `a` vai de 0 (só fundo) a 256 (só cor). Mistura vermelho e azul juntos. */
function misturar(fundo, cor, a) {
  const n = 256 - a;
  // A soma cabe em 32 bits sem sinal; Math.imul e >>> evitam contas em 64 bits.
  const rb = (Math.imul(fundo & 0xff00ff, n) + Math.imul(cor & 0xff00ff, a)) >>> 8 & 0xff00ff;
  const g = ((fundo >> 8 & 255) * n + (cor >> 8 & 255) * a) & 0xff00;
  return OPACO | rb | g;
}

/** Tocha quente em volta do jogador e luar frio no resto. */
function mapaDeLuz() {
  const mapa = new Uint8Array(LARGURA * ALTURA * 4);
  const canal = (t, tocha, a) =>
    Math.min(f32(f32(f32(f32(t) * tocha) + f32(a)) * 128), 255) | 0;
  let i = 0;
  for (let y = 0; y < ALTURA; y++) {
    for (let x = 0; x < LARGURA; x++, i += 4) {
      const dx = f32((x - 480) / 480);
      const dy = f32((y - 258) / 336);
      const d2 = f32(f32(dx * dx) + f32(dy * dy));
      let tocha = f32(1 / f32(1 + f32(d2 * 5.5)));
      tocha = f32(tocha * f32(Math.sqrt(tocha)));
      mapa[i] = canal(1.62, tocha, 0.30);
      mapa[i + 1] = canal(1.34, tocha, 0.32);
      mapa[i + 2] = canal(1.02, tocha, 0.42);
    }
  }
  return mapa;
}

function retangulo(buffer, x, y, l, a, cor) {
  const x1 = Math.min(x + l, LARGURA), y1 = Math.min(y + a, ALTURA);
  for (let py = Math.max(y, 0); py < y1; py++) {
    for (let px = Math.max(x, 0); px < x1; px++) buffer[py * LARGURA + px] = cor;
  }
}

/** Soma luz a uma cor, com limite de 255 por canal. */
function somar(p, r, g, b) {
  return OPACO
    | Math.min((p >> 16 & 255) + b, 255) << 16
    | Math.min((p >> 8 & 255) + g, 255) << 8
    | Math.min((p & 255) + r, 255);
}

/** Força da luz num ponto da elipse: 256 no centro, 0 ou menos fora dela. */
function forcaNaElipse(dx, dy, rx, ry) {
  const ex = dx * 256 / rx | 0, ey = dy * 256 / ry | 0;
  return 256 - ((ex * ex + ey * ey) >> 8);
}

// As duas funções abaixo repetem o laço em vez de receber o cálculo da cor como
// função, porque uma chamada por pixel seria cara.

/** O tiro ilumina o que está perto dele: realça as cores que já existem ali. */
function clarao(buffer, x, y) {
  const rx = 80, ry = 56;
  const x0 = Math.max(x - rx, 0), x1 = Math.min(x + rx + 1, LARGURA);
  const y0 = Math.max(y - ry, 0), y1 = Math.min(y + ry + 1, ALTURA);
  for (let py = y0; py < y1; py++) {
    for (let px = x0; px < x1; px++) {
      let f = forcaNaElipse(px - x, py - y, rx, ry);
      if (f <= 0) continue;
      f = f * f >> 8;
      const p = buffer[py * LARGURA + px];
      const r = p & 255, g = p >> 8 & 255, b = p >> 16 & 255;
      buffer[py * LARGURA + px] =
        somar(p, (r * 2 + 10) * f >> 8, ((g * 5 >> 2) + 4) * f >> 8, b * f >> 10);
    }
  }
}

function brilho(buffer, x, y, raio, forca) {
  const x0 = Math.max(x - raio, 0), x1 = Math.min(x + raio + 1, LARGURA);
  const y0 = Math.max(y - raio, 0), y1 = Math.min(y + raio + 1, ALTURA);
  for (let py = y0; py < y1; py++) {
    for (let px = x0; px < x1; px++) {
      const f = forcaNaElipse(px - x, py - y, raio, raio);
      if (f <= 0) continue;
      const v = (f * f >> 8) * forca >> 8;
      const p = py * LARGURA + px;
      buffer[p] = somar(buffer[p], v, v * 5 >> 3, v * v >> 10);
    }
  }
}

/** Globo no canto da tela, cheio na proporção da vida. */
function globoDeVida(buffer, vida, relogio) {
  const cx = 64, cy = 474, raio = 46;
  const nivel = cy + 40 - (80 * Math.max(vida, 0) / VIDA_INICIAL | 0);
  for (let y = cy - raio; y <= cy + raio; y++) {
    for (let x = cx - raio; x <= cx + raio; x++) {
      const dx = x - cx, dy = y - cy;
      const d2 = dx * dx + dy * dy;
      if (d2 > raio * raio) continue;
      const p = y * LARGURA + x;
      if (d2 > 40 * 40) {
        // Aro de metal, claro em cima à esquerda.
        const v = Math.max(18, Math.min(150, 74 - ((dx + dy) * 3 / 4 | 0)));
        buffer[p] = OPACO | (v * 5 >> 3) << 16 | (v * 3 >> 2) << 8 | v;
        continue;
      }
      // Superfície do líquido com uma ondulação triangular.
      const t = (x + (relogio >>> 2)) & 15;
      const onda = (t < 8 ? t : 15 - t) / 3 | 0;
      const esfera = 1600 - d2;
      const reflexo = Math.max(260 - (dx + 14) ** 2 - (dy + 16) ** 2, 0) / 3 | 0;
      const cor = y + onda >= nivel
        ? (6 + (esfera / 90 | 0)) << 16 | (4 + (esfera / 110 | 0)) << 8 | (60 + (esfera / 11 | 0))
        : (12 + (esfera / 140 | 0)) << 16 | (10 + (esfera / 160 | 0)) << 8 | (14 + (esfera / 110 | 0));
      buffer[p] = somar(cor, reflexo, reflexo, reflexo);
    }
  }
}
