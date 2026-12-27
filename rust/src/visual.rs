//! Visual sombrio: cena com câmera inclinada, montada com os sprites de arte.bin.
//!
//! Só lê a simulação, nunca a altera. Usa inteiros na mistura de cores e `f32`
//! sem funções trigonométricas, então a imagem também é reproduzível bit a bit.

use crate::aleatorio::Pcg32;
use crate::desenho::{ALTURA, LARGURA};
use crate::simulacao::{Jogo, Modo, PASSOS_RECARGA, VIDA_INICIAL};

pub const ZOOM_X: f32 = 1.75;
pub const ZOOM_Y: f32 = 1.225;
const CHAO_L: usize = 1024;
const CHAO_A: usize = 512;

const DIRECOES: usize = 16;
const QUADROS: usize = 18;
const Q_ATAQUE: usize = 8;
const Q_QUEDA: usize = 12;
const HEROI: usize = 2 * DIRECOES * QUADROS;
const POCAS: usize = 3 * DIRECOES * QUADROS;
const ENFEITES: usize = POCAS + 3;
const TOTAL_SPRITES: usize = ENFEITES + 5;
const PALETA_HEROI: usize = 4;
const PALETA_ENFEITE: usize = 5;
const TOTAL_PALETAS: usize = 6;

/// Distância percorrida em um ciclo de caminhada.
const CICLO_ZUMBI: f32 = 40.0;
const CICLO_HEROI: f32 = 52.0;
const DISTANCIA_ATAQUE: f32 = 34.0;
const PASSOS_POR_QUADRO_QUEDA: u32 = 4;
const DURACAO_CORPO: u32 = 900;
const PASSOS_SUMINDO: u32 = 128;
const MAXIMO_CORPOS: usize = 400;
const GOTAS_POR_MORTE: u32 = 10;
/// Altura do tiro na tela, acima do ponto no chão.
const ALTURA_TIRO: i32 = 37;
const LADO_ENFEITE: i32 = 110;

struct Sprite {
    /// Posição da primeira linha na tabela de linhas.
    linha: usize,
    ox: i32,
    oy: i32,
    largura: i32,
    altura: i32,
}

/// Trecho visível de uma linha de um sprite.
struct Linha {
    pixel: usize,
    x: i32,
    quantidade: i32,
}

pub struct Arte {
    paletas: Vec<u32>,
    chao: Vec<u32>,
    sprites: Vec<Sprite>,
    linhas: Vec<Linha>,
    /// Dois bytes por pixel: índice de cor e opacidade.
    pixels: Vec<u8>,
}

impl Arte {
    /// Lê o arquivo; devolve None se o formato não conferir.
    pub fn ler(b: &[u8]) -> Option<Arte> {
        let u32_em = |p: usize| Some(u32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?));
        let i16_em = |p: usize| Some(i16::from_le_bytes(b.get(p..p + 2)?.try_into().ok()?) as i32);
        if b.get(..4)? != b"ARTE"
            || u32_em(4)? as usize != TOTAL_PALETAS
            || u32_em(8)? as usize != TOTAL_SPRITES
        {
            return None;
        }
        let mut p = 12;
        let mut paletas = Vec::with_capacity(TOTAL_PALETAS * 256);
        for _ in 0..TOTAL_PALETAS * 256 {
            paletas.push(u32_em(p)?);
            p += 4;
        }
        let mut chao = Vec::with_capacity(CHAO_L * CHAO_A);
        for cor in b.get(p..p + CHAO_L * CHAO_A * 3)?.chunks_exact(3) {
            chao.push(u32::from_le_bytes([cor[0], cor[1], cor[2], 255]));
        }
        p += CHAO_L * CHAO_A * 3;
        let mut sprites = Vec::with_capacity(TOTAL_SPRITES);
        for _ in 0..TOTAL_SPRITES {
            sprites.push(Sprite {
                linha: u32_em(p)? as usize,
                ox: i16_em(p + 4)?,
                oy: i16_em(p + 6)?,
                largura: i16_em(p + 8)?,
                altura: i16_em(p + 10)?,
            });
            p += 12;
        }
        let total_linhas = sprites.last().map(|s| s.linha + s.altura as usize)?;
        let mut linhas = Vec::with_capacity(total_linhas);
        for _ in 0..total_linhas {
            linhas.push(Linha { pixel: u32_em(p)? as usize, x: i16_em(p + 4)?, quantidade: i16_em(p + 6)? });
            p += 8;
        }
        let pixels = b.get(p..)?.to_vec();
        let fim = linhas.last().map(|l| l.pixel + l.quantidade as usize)?;
        (fim * 2 == pixels.len()).then_some(Arte { paletas, chao, sprites, linhas, pixels })
    }
}

/// Aparência de um zumbi, na mesma posição da lista da simulação.
#[derive(Clone, Copy)]
struct Corpo {
    x: f32,
    y: f32,
    fase: f32,
    dir: u8,
    /// Dois modelos vezes quatro paletas.
    tipo: u8,
}

struct Cadaver {
    x: f32,
    y: f32,
    dir: u8,
    tipo: u8,
    poca: u8,
    idade: u32,
}

struct Gota {
    x: f32,
    y: f32,
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
}

pub struct Visual {
    arte: Arte,
    /// Fator de luz por pixel e canal; 128 = cor original.
    luz: Vec<[u8; 4]>,
    sorteio: Pcg32,
    relogio: u32,
    corpos: Vec<Corpo>,
    cadaveres: Vec<Cadaver>,
    gotas: Vec<Gota>,
    heroi: Corpo,
    heroi_andando: bool,
    desde_tiro: u32,
    desde_fim: u32,
    /// Ordenação por linha da tela: primeiro de cada linha e próximo de cada um.
    primeiro: Vec<u32>,
    proximo: Vec<u32>,
}

/// Direção de 0 a 15, em sentido horário na tela, a partir da direita.
fn direcao(dx: f32, dy: f32) -> u8 {
    let (ax, ay) = (dx.abs(), dy.abs());
    // Tangentes de 11,25, 33,75, 56,25 e 78,75 graus.
    let mut s = if ay < ax * 0.19891237 {
        0
    } else if ay < ax * 0.6681786 {
        1
    } else if ay < ax * 1.4966058 {
        2
    } else if ay < ax * 5.0273395 {
        3
    } else {
        4
    };
    if dx < 0.0 {
        s = 8 - s;
    }
    if dy < 0.0 {
        s = (16 - s) & 15;
    }
    s
}

/// Gira um passo de `atual` para `alvo` pelo lado mais curto.
fn girar(atual: u8, alvo: u8) -> u8 {
    let falta = (alvo.wrapping_sub(atual)) & 15;
    match falta {
        0 => atual,
        1..=8 => (atual + 1) & 15,
        _ => (atual + 15) & 15,
    }
}

impl Visual {
    pub fn novo(arte: Arte) -> Visual {
        let corpo = Corpo { x: 0.0, y: 0.0, fase: 0.0, dir: 4, tipo: 0 };
        let mut v = Visual {
            arte,
            luz: mapa_de_luz(),
            sorteio: Pcg32::novo(0),
            relogio: 0,
            corpos: Vec::new(),
            cadaveres: Vec::new(),
            gotas: Vec::new(),
            heroi: corpo,
            heroi_andando: false,
            desde_tiro: 1000,
            desde_fim: 0,
            primeiro: Vec::new(),
            proximo: Vec::new(),
        };
        v.reiniciar();
        v
    }

    /// Chamado a cada `iniciar`.
    pub fn reiniciar(&mut self) {
        self.sorteio = Pcg32::novo(0);
        self.relogio = 0;
        self.corpos.clear();
        self.cadaveres.clear();
        self.gotas.clear();
        self.heroi = Corpo { x: 0.0, y: 0.0, fase: 0.0, dir: 4, tipo: 0 };
        self.heroi_andando = false;
        self.desde_tiro = 1000;
        self.desde_fim = 0;
    }

    fn novo_corpo(&mut self, jogo: &Jogo, x: f32, y: f32) -> Corpo {
        let sorteado = self.sorteio.proximo();
        Corpo {
            x,
            y,
            fase: (sorteado >> 8 & 31) as f32,
            dir: direcao(jogo.x - x, jogo.y - y),
            tipo: (sorteado & 7) as u8,
        }
    }

    /// Avança as animações. Deve ser chamado uma vez depois de cada passo.
    pub fn animar(&mut self, jogo: &Jogo) {
        self.relogio += 1;
        self.acompanhar_lista(jogo);

        for (i, (c, z)) in self.corpos.iter_mut().zip(&jogo.zumbis).enumerate() {
            let (dx, dy) = (jogo.x - z.x, jogo.y - z.y);
            if (self.relogio + i as u32) % 3 == 0 {
                c.dir = girar(c.dir, direcao(dx, dy));
            }
            // As pernas acompanham o quanto ele realmente se moveu.
            c.fase += (z.x - c.x).abs().max((z.y - c.y).abs());
            if c.fase >= CICLO_ZUMBI {
                c.fase -= CICLO_ZUMBI;
            }
            c.x = z.x;
            c.y = z.y;
        }

        self.cadaveres.retain_mut(|c| {
            c.idade += 1;
            c.idade < DURACAO_CORPO
        });
        self.gotas.retain_mut(|g| {
            g.x += g.vx;
            g.y += g.vy;
            g.z += g.vz;
            g.vz -= 0.25;
            g.z > 0.0
        });
        self.animar_heroi(jogo);
    }

    /// Repete na lista de corpos as mesmas entradas e saídas da simulação.
    fn acompanhar_lista(&mut self, jogo: &Jogo) {
        let retirados = if jogo.modo == Modo::Jogo { jogo.mortos.len() } else { 0 };
        // Os novos entram no fim, antes da retirada dos mortos. Quem é novo
        // nasce longe dos tiros, então nunca morre no mesmo passo.
        let antes = self.corpos.len();
        for i in antes..jogo.zumbis.len() + retirados {
            let z = jogo.zumbis[i - retirados];
            let c = self.novo_corpo(jogo, z.x, z.y);
            self.corpos.push(c);
        }
        for &i in &jogo.mortos {
            let c = self.corpos[i as usize];
            self.matar(jogo, c);
        }
        match jogo.modo {
            Modo::Jogo => {
                let mut mortos = jogo.mortos.iter().peekable();
                let mut i = 0;
                self.corpos.retain(|_| {
                    let morto = mortos.next_if(|&&m| m == i).is_some();
                    i += 1;
                    !morto
                });
            }
            Modo::Teste => {
                for &i in &jogo.mortos {
                    let z = jogo.zumbis[i as usize];
                    self.corpos[i as usize] = self.novo_corpo(jogo, z.x, z.y);
                }
            }
        }
    }

    fn matar(&mut self, jogo: &Jogo, c: Corpo) {
        if self.cadaveres.len() == MAXIMO_CORPOS {
            self.cadaveres.remove(0);
        }
        let poca = self.sorteio.ate(3) as u8;
        self.cadaveres.push(Cadaver { x: c.x, y: c.y, dir: c.dir, tipo: c.tipo, poca, idade: 0 });
        // O sangue espirra para longe do jogador.
        let (dx, dy) = (c.x - jogo.x, c.y - jogo.y);
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        for _ in 0..GOTAS_POR_MORTE {
            let mut acaso = || self.sorteio.ate(256) as f32 / 256.0;
            self.gotas.push(Gota {
                x: c.x,
                y: c.y,
                z: 18.0 + 14.0 * acaso(),
                vx: dx / d * 1.5 + acaso() * 2.4 - 1.2,
                vy: dy / d * 1.5 + acaso() * 2.4 - 1.2,
                vz: acaso() * 3.0,
            });
        }
    }

    fn animar_heroi(&mut self, jogo: &Jogo) {
        let h = &mut self.heroi;
        if jogo.fim {
            self.desde_fim += 1;
            return;
        }
        let (dx, dy) = (jogo.x - h.x, jogo.y - h.y);
        self.heroi_andando = dx != 0.0 || dy != 0.0;
        self.desde_tiro += 1;
        if jogo.recarga == PASSOS_RECARGA {
            self.desde_tiro = 0;
        }
        // Mira no alvo enquanto atira; sem alvo, olha para onde anda.
        if self.desde_tiro < 30 {
            h.dir = girar(h.dir, direcao(jogo.mira.0, jogo.mira.1));
        } else if self.heroi_andando {
            h.dir = girar(h.dir, direcao(dx, dy));
        }
        if self.heroi_andando {
            // Andar de costas para a mira inverte a caminhada.
            let falta = direcao(dx, dy).wrapping_sub(h.dir) & 15;
            let avanco = (dx * dx + dy * dy).sqrt();
            h.fase += if (5..=11).contains(&falta) { CICLO_HEROI - avanco } else { avanco };
            if h.fase >= CICLO_HEROI {
                h.fase -= CICLO_HEROI;
            }
        }
        h.x = jogo.x;
        h.y = jogo.y;
    }

    pub fn desenhar(&mut self, jogo: &Jogo, buffer: &mut [u32]) {
        let cam_x = (jogo.x * ZOOM_X).floor() as i32 - LARGURA as i32 / 2;
        let cam_y = (jogo.y * ZOOM_Y).floor() as i32 - ALTURA as i32 / 2;
        let tela = |x: f32, y: f32| {
            ((x * ZOOM_X).floor() as i32 - cam_x, (y * ZOOM_Y).floor() as i32 - cam_y)
        };

        self.desenhar_chao(buffer, cam_x, cam_y);
        for c in &self.cadaveres {
            let (x, y) = tela(c.x, c.y);
            // A poça cresce em opacidade enquanto o corpo cai.
            let some = ((DURACAO_CORPO - c.idade) * 256 / PASSOS_SUMINDO).min(256);
            let surge = (c.idade * 8).min(256);
            self.sprite(buffer, POCAS + c.poca as usize, PALETA_ENFEITE, x, y, some * surge >> 8);
        }
        for c in &self.cadaveres {
            let (x, y) = tela(c.x, c.y);
            let some = ((DURACAO_CORPO - c.idade) * 256 / PASSOS_SUMINDO).min(256);
            let quadro = Q_QUEDA + (c.idade / PASSOS_POR_QUADRO_QUEDA).min(5) as usize;
            self.sprite_zumbi(buffer, c.tipo, c.dir, quadro, x, y, some);
        }
        self.desenhar_personagens(jogo, buffer, tela);
        // Reaparece translúcido por cima de todos, para não sumir na multidão.
        self.desenhar_heroi(jogo, buffer, 120);
        for g in &self.gotas {
            let (x, y) = tela(g.x, g.y);
            retangulo(buffer, x, y - (g.z * 1.25) as i32, 2, 2, 0xFF10_1078);
        }
        self.iluminar(jogo, buffer);
        for t in &jogo.tiros {
            let (x, y) = tela(t.x, t.y);
            clarao(buffer, x, y);
            // Rastro: pontos de luz cada vez mais fracos atrás do virote.
            for k in 0..12 {
                let atras = k as f32 * 1.6;
                let px = x - (t.vx * 0.1 * atras * ZOOM_X) as i32;
                let py = y - ALTURA_TIRO - (t.vy * 0.1 * atras * ZOOM_Y) as i32;
                brilho(buffer, px, py, if k == 0 { 9 } else { 6 }, 190 - k * 15);
            }
        }
        if jogo.modo == Modo::Jogo {
            globo_de_vida(buffer, jogo.vida, self.relogio);
        }
    }

    fn desenhar_chao(&self, buffer: &mut [u32], cam_x: i32, cam_y: i32) {
        let inicio = cam_x.rem_euclid(CHAO_L as i32) as usize;
        for (y, linha) in buffer.chunks_exact_mut(LARGURA).enumerate() {
            let ly = (y as i32 + cam_y).rem_euclid(CHAO_A as i32) as usize;
            let origem = &self.arte.chao[ly * CHAO_L..(ly + 1) * CHAO_L];
            let primeira = LARGURA.min(CHAO_L - inicio);
            linha[..primeira].copy_from_slice(&origem[inicio..inicio + primeira]);
            linha[primeira..].copy_from_slice(&origem[..LARGURA - primeira]);
        }
        // Enfeites espalhados: cada quadrado do mapa sorteia o seu, sempre igual.
        let lado_x = LADO_ENFEITE * 7 / 4;
        let lado_y = LADO_ENFEITE * 49 / 40;
        for cy in (cam_y - 40).div_euclid(lado_y)..=(cam_y + ALTURA as i32 + 40).div_euclid(lado_y) {
            for cx in (cam_x - 40).div_euclid(lado_x)..=(cam_x + LARGURA as i32 + 40).div_euclid(lado_x) {
                let mut h = (cx as u32).wrapping_mul(0x9E37_79B1) ^ (cy as u32).wrapping_mul(0x85EB_CA77);
                h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
                h ^= h >> 13;
                let tipo = (h & 15) as usize;
                if tipo >= 8 {
                    continue;
                }
                let x = cx * lado_x + (h >> 8 & 127) as i32 - cam_x;
                let y = cy * lado_y + (h >> 16 & 127) as i32 - cam_y;
                self.sprite(buffer, POCAS + tipo, PALETA_ENFEITE, x, y, if tipo < 3 { 150 } else { 256 });
            }
        }
    }

    /// Desenha de cima para baixo na tela, para que os da frente cubram os outros.
    fn desenhar_personagens(&mut self, jogo: &Jogo, buffer: &mut [u32], tela: impl Fn(f32, f32) -> (i32, i32)) {
        const FOLGA: i32 = 90;
        const NENHUM: u32 = u32::MAX;
        let linhas = ALTURA + 2 * FOLGA as usize;
        self.primeiro.clear();
        self.primeiro.resize(linhas, NENHUM);
        self.proximo.clear();
        self.proximo.resize(self.corpos.len() + 1, NENHUM);
        // Do último para o primeiro: cada linha fica em ordem crescente de índice.
        // O herói entra por último e fica atrás dos zumbis da mesma linha.
        for i in (0..self.corpos.len()).rev() {
            let (x, y) = tela(self.corpos[i].x, self.corpos[i].y);
            if x > -FOLGA && x < LARGURA as i32 + FOLGA && y >= -FOLGA && y < ALTURA as i32 + FOLGA {
                let linha = (y + FOLGA) as usize;
                self.proximo[i] = self.primeiro[linha];
                self.primeiro[linha] = i as u32;
            }
        }
        let heroi = self.corpos.len();
        let linha = ALTURA / 2 + FOLGA as usize;
        self.proximo[heroi] = self.primeiro[linha];
        self.primeiro[linha] = heroi as u32;

        for linha in 0..linhas {
            let mut i = self.primeiro[linha];
            while i != NENHUM {
                if i as usize == heroi {
                    self.desenhar_heroi(jogo, buffer, 256);
                } else {
                    let c = self.corpos[i as usize];
                    let (x, y) = tela(c.x, c.y);
                    let (dx, dy) = (c.x - jogo.x, c.y - jogo.y);
                    let quadro = if dx * dx + dy * dy < DISTANCIA_ATAQUE * DISTANCIA_ATAQUE {
                        Q_ATAQUE + ((self.relogio / 8 + c.tipo as u32) % 4) as usize
                    } else {
                        (c.fase * (8.0 / CICLO_ZUMBI)) as usize & 7
                    };
                    self.sprite_zumbi(buffer, c.tipo, c.dir, quadro, x, y, 256);
                }
                i = self.proximo[i as usize];
            }
        }
    }

    fn desenhar_heroi(&self, jogo: &Jogo, buffer: &mut [u32], opacidade: u32) {
        let quadro = if jogo.fim {
            Q_QUEDA + (self.desde_fim / 6).min(5) as usize
        } else if self.heroi_andando {
            (self.heroi.fase * (8.0 / CICLO_HEROI)) as usize & 7
        } else {
            Q_ATAQUE + (self.desde_tiro / 3).min(2) as usize
        };
        let sprite = HEROI + self.heroi.dir as usize * QUADROS + quadro;
        self.sprite(buffer, sprite, PALETA_HEROI, LARGURA as i32 / 2, ALTURA as i32 / 2, opacidade);
    }

    fn sprite_zumbi(&self, buffer: &mut [u32], tipo: u8, dir: u8, quadro: usize, x: i32, y: i32, opacidade: u32) {
        let modelo = (tipo & 1) as usize;
        let sprite = (modelo * DIRECOES + dir as usize) * QUADROS + quadro;
        self.sprite(buffer, sprite, (tipo >> 1) as usize, x, y, opacidade);
    }

    /// Copia um sprite com o ponto de apoio em (x, y). `opacidade` vai de 0 a 256.
    fn sprite(&self, buffer: &mut [u32], qual: usize, paleta: usize, x: i32, y: i32, opacidade: u32) {
        let s = &self.arte.sprites[qual];
        let cores = &self.arte.paletas[paleta * 256..(paleta + 1) * 256];
        let (esquerda, topo) = (x + s.ox, y + s.oy);
        if esquerda >= LARGURA as i32 || esquerda + s.largura <= 0 {
            return;
        }
        for py in topo.max(0)..(topo + s.altura).min(ALTURA as i32) {
            let l = &self.arte.linhas[s.linha + (py - topo) as usize];
            let inicio = esquerda + l.x;
            let x0 = inicio.max(0);
            let x1 = (inicio + l.quantidade).min(LARGURA as i32);
            if x0 >= x1 {
                continue;
            }
            let base = py as usize * LARGURA;
            let destino = &mut buffer[base + x0 as usize..base + x1 as usize];
            let primeiro = (l.pixel + (x0 - inicio) as usize) * 2;
            let origem = &self.arte.pixels[primeiro..primeiro + destino.len() * 2];
            for (d, o) in destino.iter_mut().zip(origem.chunks_exact(2)) {
                let a = o[1] as u32;
                if a != 0 {
                    // 0..255 vira 0..256 para que opaco cubra por completo.
                    let a = (a + (a >> 7)) * opacidade >> 8;
                    *d = misturar(*d, cores[o[0] as usize], a);
                }
            }
        }
    }

    fn iluminar(&self, jogo: &Jogo, buffer: &mut [u32]) {
        // Nos primeiros instantes depois de um golpe, a cena fica avermelhada.
        let ferido = jogo.modo == Modo::Jogo && (jogo.invulneravel > 22 || jogo.fim);
        let frio = if ferido { 100 } else { 128 };
        for (p, l) in buffer.iter_mut().zip(&self.luz) {
            let r = ((*p & 255) * l[0] as u32 >> 7).min(255);
            let g = ((*p >> 8 & 255) * l[1] as u32 * frio >> 14).min(255);
            let b = ((*p >> 16 & 255) * l[2] as u32 * frio >> 14).min(255);
            *p = 0xFF00_0000 | b << 16 | g << 8 | r;
        }
    }
}

/// `a` vai de 0 (só fundo) a 256 (só cor). Mistura vermelho e azul juntos.
fn misturar(fundo: u32, cor: u32, a: u32) -> u32 {
    let n = 256 - a;
    let rb = ((fundo & 0xFF00FF) * n + (cor & 0xFF00FF) * a) >> 8 & 0xFF00FF;
    let g = ((fundo >> 8 & 255) * n + (cor >> 8 & 255) * a) & 0xFF00;
    0xFF00_0000 | rb | g
}

/// Tocha quente em volta do jogador e luar frio no resto.
fn mapa_de_luz() -> Vec<[u8; 4]> {
    let mut mapa = Vec::with_capacity(LARGURA * ALTURA);
    for y in 0..ALTURA {
        for x in 0..LARGURA {
            let dx = (x as f32 - 480.0) / 480.0;
            let dy = (y as f32 - 258.0) / 336.0;
            let d2 = dx * dx + dy * dy;
            let tocha = 1.0 / (1.0 + d2 * 5.5);
            let tocha = tocha * tocha.sqrt();
            let canal = |t: f32, a: f32| ((t * tocha + a) * 128.0).min(255.0) as u8;
            mapa.push([canal(1.62, 0.30), canal(1.34, 0.32), canal(1.02, 0.42), 0]);
        }
    }
    mapa
}

fn retangulo(buffer: &mut [u32], x: i32, y: i32, l: i32, a: i32, cor: u32) {
    for py in y.max(0)..(y + a).min(ALTURA as i32) {
        for px in x.max(0)..(x + l).min(LARGURA as i32) {
            buffer[py as usize * LARGURA + px as usize] = cor;
        }
    }
}

/// Visita os pixels de uma elipse; `forca` vai de 256 no centro a 0 na borda.
fn elipse(buffer: &mut [u32], x: i32, y: i32, rx: i32, ry: i32, mut f: impl FnMut(&mut u32, u32)) {
    for py in (y - ry).max(0)..(y + ry + 1).min(ALTURA as i32) {
        for px in (x - rx).max(0)..(x + rx + 1).min(LARGURA as i32) {
            let (dx, dy) = ((px - x) * 256 / rx, (py - y) * 256 / ry);
            let d2 = (dx * dx + dy * dy) >> 8;
            if d2 < 256 {
                f(&mut buffer[py as usize * LARGURA + px as usize], (256 - d2) as u32);
            }
        }
    }
}

fn somar(p: &mut u32, r: u32, g: u32, b: u32) {
    let r = ((*p & 255) + r).min(255);
    let g = ((*p >> 8 & 255) + g).min(255);
    let b = ((*p >> 16 & 255) + b).min(255);
    *p = 0xFF00_0000 | b << 16 | g << 8 | r;
}

/// O tiro ilumina o que está perto dele: realça as cores que já existem ali.
fn clarao(buffer: &mut [u32], x: i32, y: i32) {
    elipse(buffer, x, y, 80, 56, |p, f| {
        let f = f * f >> 8;
        let (r, g, b) = (*p & 255, *p >> 8 & 255, *p >> 16 & 255);
        somar(p, (r * 2 + 10) * f >> 8, (g * 5 / 4 + 4) * f >> 8, b * f >> 10);
    });
}

fn brilho(buffer: &mut [u32], x: i32, y: i32, raio: i32, forca: i32) {
    let forca = forca as u32;
    elipse(buffer, x, y, raio, raio, |p, f| {
        let f = (f * f >> 8) * forca >> 8;
        somar(p, f, f * 5 / 8, f * f >> 10);
    });
}

/// Globo no canto da tela, cheio na proporção da vida.
fn globo_de_vida(buffer: &mut [u32], vida: i32, relogio: u32) {
    let (cx, cy, raio) = (64i32, 474i32, 46i32);
    let nivel = cy + 40 - 80 * vida.max(0) / VIDA_INICIAL;
    for y in cy - raio..=cy + raio {
        for x in cx - raio..=cx + raio {
            let (dx, dy) = (x - cx, y - cy);
            let d2 = dx * dx + dy * dy;
            if d2 > raio * raio {
                continue;
            }
            let p = &mut buffer[y as usize * LARGURA + x as usize];
            if d2 > 40 * 40 {
                // Aro de metal, claro em cima à esquerda.
                let v = (74 - (dx + dy) * 3 / 4).clamp(18, 150) as u32;
                *p = 0xFF00_0000 | (v * 5 / 8) << 16 | (v * 3 / 4) << 8 | v;
                continue;
            }
            // Superfície do líquido com uma ondulação triangular.
            let t = (x + (relogio / 4) as i32) & 15;
            let onda = (if t < 8 { t } else { 15 - t }) / 3;
            let esfera = (1600 - d2) as u32;
            let (dbx, dby) = (dx + 14, dy + 16);
            let reflexo = (260 - dbx * dbx - dby * dby).max(0) as u32 / 3;
            let (r, g, b) = if y + onda >= nivel {
                (60 + esfera / 11, 4 + esfera / 110, 6 + esfera / 90)
            } else {
                (14 + esfera / 110, 10 + esfera / 160, 12 + esfera / 140)
            };
            *p = 0xFF00_0000 | b << 16 | g << 8 | r;
            somar(p, reflexo, reflexo, reflexo);
        }
    }
}
