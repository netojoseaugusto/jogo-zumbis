//! Gera web/arte.bin: sprites, chão e paletas do visual detalhado.
//!
//! Os personagens são modelos 3D descritos por funções de distância (SDF) e
//! renderizados aqui em 16 direções. O jogo só copia os sprites prontos, então
//! um port não precisa refazer nada disto: basta ler o arquivo (ver VISUAL.md).
//!
//! Uso, em rust/: cargo run --release --example gerar_arte
//! Com um argumento, grava também uma amostra ampliada em PPM nesse caminho.

use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicUsize, Ordering};

// Projeção: 1 px do mapa vale 1,75 px na horizontal e 1,225 px na vertical.
const ZOOM: f32 = 1.75;
const SEN: f32 = 0.7;
const COS: f32 = 0.714_142_84;

const DIRECOES: usize = 16;
const ANDAR: usize = 8;
const ATACAR: usize = 4;
const CAIR: usize = 6;
const QUADROS: usize = ANDAR + ATACAR + CAIR;
const AMOSTRAS: usize = 3;

type V = [f32; 3];
fn soma(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn vezes(a: V, k: f32) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn esc(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn tam(a: V) -> f32 { esc(a, a).sqrt() }
fn norm(a: V) -> V { vezes(a, 1.0 / tam(a).max(1e-6)) }
fn mistura(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn suave(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------- ruído ----------

fn sorte(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343)
        ^ (y as u32).wrapping_mul(0xd8163841)
        ^ (z as u32).wrapping_mul(0xcb1ab31f);
    h = (h ^ (h >> 13)).wrapping_mul(0x5bd1e995);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

fn ruido(p: V) -> f32 {
    let i = [p[0].floor(), p[1].floor(), p[2].floor()];
    let f: Vec3 = [p[0] - i[0], p[1] - i[1], p[2] - i[2]].map(|t| t * t * (3.0 - 2.0 * t));
    let c = |a: i32, b: i32, d: i32| sorte(i[0] as i32 + a, i[1] as i32 + b, i[2] as i32 + d);
    let x = |b, d| mistura(c(0, b, d), c(1, b, d), f[0]);
    let y = |d| mistura(x(0, d), x(1, d), f[1]);
    mistura(y(0), y(1), f[2])
}
type Vec3 = [f32; 3];

/// Ruído 2D que se repete a cada `n` x `m` células.
fn ruido_ciclico(u: f32, v: f32, n: i32, m: i32, s: i32) -> f32 {
    let (x, y) = (u * n as f32, v * m as f32);
    let (i, j) = (x.floor(), y.floor());
    let (a, b) = (x - i, y - j);
    let (a, b) = (a * a * (3.0 - 2.0 * a), b * b * (3.0 - 2.0 * b));
    let c = |p: i32, q: i32| sorte((i as i32 + p).rem_euclid(n), (j as i32 + q).rem_euclid(m), s);
    mistura(mistura(c(0, 0), c(1, 0), a), mistura(c(0, 1), c(1, 1), a), b)
}

// ---------- formas ----------

/// Cone arredondado: cápsula com raios diferentes nas pontas.
#[derive(Clone, Copy)]
struct Osso { a: V, b: V, ra: f32, rb: f32, mat: u8, k: f32 }

fn dist_osso(p: V, o: &Osso) -> f32 {
    let (pa, ba) = (sub(p, o.a), sub(o.b, o.a));
    let h = (esc(pa, ba) / esc(ba, ba).max(1e-6)).clamp(0.0, 1.0);
    tam(sub(pa, vezes(ba, h))) - mistura(o.ra, o.rb, h)
}

fn uniao(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

// Materiais. O índice de cor é material * 32 + tom.
const SOMBRA: u8 = 0;
const PELE: u8 = 1;
const CAMISA: u8 = 2;
const CALCA: u8 = 3;
const CABELO: u8 = 4;
const SANGUE: u8 = 5;
const OSSO: u8 = 6;
const BRILHO: u8 = 7;
// O herói usa outra paleta com os mesmos números.
const COURO: u8 = 1;
const CAPA: u8 = 2;
const CALCA_H: u8 = 3;
const MADEIRA: u8 = 4;
const CACHECOL: u8 = 5;
const METAL: u8 = 6;

struct Modelo { ossos: Vec<Osso>, zumbi: bool, centro: V, raio: f32, sem: f32 }

impl Modelo {
    fn dist(&self, p: V) -> (f32, u8) {
        let longe = tam(sub(p, self.centro)) - self.raio;
        if longe > 6.0 {
            return (longe, SOMBRA);
        }
        let mut por_mat = [1e9f32; 8];
        for o in &self.ossos {
            let d = dist_osso(p, o);
            let m = &mut por_mat[o.mat as usize];
            *m = uniao(*m, d, o.k);
        }
        let mut melhor = (1e9, SOMBRA);
        for (m, &d) in por_mat.iter().enumerate() {
            if d < melhor.0 {
                melhor = (d, m as u8);
            }
        }
        melhor
    }

    /// Superfície com dobras e rasgos, usada nos últimos passos e na normal.
    fn dist_fina(&self, p: V, local: V) -> f32 {
        let (d, m) = self.dist(p);
        if d > 1.5 || m == BRILHO || m == METAL && !self.zumbi {
            return d;
        }
        let q = vezes(soma(local, [self.sem, 0.0, 0.0]), 0.55);
        let forca = if self.zumbi { 1.0 } else { 0.45 };
        d + ((ruido(q) - 0.5) * 0.9 + (ruido(vezes(q, 2.3)) - 0.5) * 0.35) * forca
    }
}

// ---------- poses ----------

/// Rotação no plano frente/cima, a partir do vertical.
fn haste(de: V, comprimento: f32, frente: f32, lado: f32) -> V {
    soma(de, vezes([lado.sin(), frente.sin() * lado.cos(), frente.cos() * lado.cos()], comprimento))
}

struct Montagem { ossos: Vec<Osso> }
impl Montagem {
    fn osso(&mut self, a: V, b: V, ra: f32, rb: f32, mat: u8, k: f32) {
        self.ossos.push(Osso { a, b, ra, rb, mat, k });
    }
    fn bola(&mut self, a: V, r: f32, mat: u8, k: f32) {
        self.osso(a, soma(a, [0.0, 0.0, 0.01]), r, r, mat, k);
    }
}

/// Coordenadas locais: x = direita, y = frente, z = cima; origem entre os pés.
fn pose_zumbi(corpo: usize, quadro: usize) -> Vec<Osso> {
    let gordo = corpo == 1;
    let fase;
    let (mut ataque, mut queda) = (0.0, 0.0);
    if quadro < ANDAR {
        fase = quadro as f32 / ANDAR as f32 * TAU;
    } else if quadro < ANDAR + ATACAR {
        ataque = [0.35, 1.0, 0.7, 0.1][quadro - ANDAR];
        fase = 0.5;
    } else {
        queda = (quadro - ANDAR - ATACAR + 1) as f32 / CAIR as f32;
        fase = 0.9;
    }
    let g = if gordo { 1.0 } else { 0.0 };
    let mut m = Montagem { ossos: Vec::new() };
    let balanco = fase.sin();
    let quadril = [balanco * 1.2, 0.0, 21.0 - fase.cos().abs() * 0.8];
    let curva = 0.38 - 0.1 * g + 0.25 * ataque + 0.05 * (2.0 * fase).sin() - queda * 0.5;
    let peito = haste(quadril, 12.5, curva, -balanco * 0.09);
    let pescoco = haste(peito, 5.0, curva + 0.35, 0.05);
    let cabeca = haste(pescoco, 4.2, curva + 0.2 - queda * 0.6, 0.28 - balanco * 0.12);

    for lado in [-1.0f32, 1.0] {
        // Perna direita arrastada: passada menor e joelho mais duro.
        let forca = if lado > 0.0 { 0.36 } else { 0.55 };
        let f = fase + if lado > 0.0 { 0.0 } else { PI };
        let coxa = f.sin() * forca + 0.12;
        let joelho = 0.18 + (f.cos().max(0.0)) * forca * 1.3;
        let anca = soma(quadril, [lado * (3.0 + g), 0.0, -0.5]);
        let j = soma(anca, vezes([lado * 0.08, coxa.sin(), -coxa.cos()], 10.2));
        let canela = coxa - joelho;
        let pe = soma(j, vezes([lado * 0.04, canela.sin(), -canela.cos()], 9.6));
        m.osso(anca, j, 3.5 + g, 2.6, CALCA, 1.5);
        m.osso(j, soma(j, vezes(sub(pe, j), 0.72)), 2.6, 2.4, CALCA, 1.0);
        m.osso(j, pe, 1.9, 1.5, PELE, 0.8);
        m.osso(pe, soma(pe, [lado * 0.8, 4.2, -0.6]), 1.7, 1.3, PELE, 1.0);

        let ombro = soma(peito, [lado * (6.6 + g), 0.3, 1.0]);
        let erguer = if lado > 0.0 { 1.15 } else { 0.75 };
        let ang = erguer + 0.16 * (fase + lado).sin() + ataque * 0.75 - queda * 1.4;
        let dir = |a: f32, abrir: f32| [lado * abrir, a.sin(), -a.cos()];
        let cotovelo = soma(ombro, vezes(norm(dir(ang, 0.32 + queda * 0.8)), 8.4));
        let mao = soma(cotovelo, vezes(norm(dir(ang + 0.55 - ataque * 0.7, -0.15 + queda)), 8.6));
        m.osso(ombro, cotovelo, 3.0 + g * 0.5, 2.2, CAMISA, 1.5);
        m.osso(cotovelo, mao, 1.9, 1.4, PELE, 1.0);
        m.bola(mao, 1.8, PELE, 1.0);
        let ponta = norm(sub(mao, cotovelo));
        for d in [-1.0f32, 0.0, 1.0] {
            let raiz = soma(mao, vezes(ponta, 1.0));
            let dedo = soma(raiz, soma(vezes(ponta, 2.8), [d * 1.3, 0.0, -0.9]));
            m.osso(raiz, dedo, 0.75, 0.4, PELE, 0.5);
        }
    }

    let barriga = haste(quadril, 4.5, curva + 0.1, 0.0);
    m.osso(quadril, barriga, 4.4 + 1.5 * g, 4.7 + 2.6 * g, CAMISA, 2.0);
    m.osso(barriga, peito, 4.7 + 2.4 * g, 5.6 + 0.7 * g, CAMISA, 2.5);
    m.osso(soma(peito, [-5.2, 0.0, 0.6]), soma(peito, [5.2, 0.0, 0.6]), 3.6, 3.6, CAMISA, 2.5);
    if gordo {
        m.bola(soma(barriga, [0.0, 4.2, -0.6]), 5.4, PELE, 1.5);
    } else {
        // Costelas à mostra no lado aberto da camisa.
        for i in 0..3 {
            let z = -1.0 - i as f32 * 2.1;
            m.osso(soma(peito, [0.6, 5.0 + z * 0.1, z]), soma(peito, [4.8, 3.4, z + 0.7]), 0.8, 0.6, OSSO, 0.3);
        }
    }
    m.osso(peito, pescoco, 3.0, 2.2, PELE, 1.5);
    m.bola(cabeca, 4.3, PELE, 1.5);
    let queixo = soma(cabeca, [0.3, 2.4, -3.0]);
    m.osso(soma(cabeca, [0.0, 0.8, -1.2]), queixo, 3.0, 1.7, PELE, 1.0);
    m.osso(soma(cabeca, [-0.9, 3.9, -2.4]), soma(cabeca, [1.2, 3.9, -2.4]), 0.9, 0.9, SANGUE, 0.4);
    for lado in [-1.0f32, 1.0] {
        m.bola(soma(cabeca, [lado * 1.6, 3.85, 0.5]), 0.62, BRILHO, 0.2);
    }
    if !gordo {
        m.osso(soma(cabeca, [0.0, -1.4, 1.8]), soma(cabeca, [-1.0, -3.4, -2.6]), 3.6, 2.4, CABELO, 1.5);
        m.osso(soma(cabeca, [2.0, -1.0, 1.6]), soma(cabeca, [3.4, -1.8, -3.4]), 2.0, 0.9, CABELO, 1.0);
    }
    cair(&mut m.ossos, queda, -1.0);
    m.ossos
}

fn pose_heroi(quadro: usize) -> Vec<Osso> {
    let (mut fase, mut passo, mut queda, mut coice) = (0.0, 0.0, 0.0, 0.0);
    if quadro < ANDAR {
        fase = quadro as f32 / ANDAR as f32 * TAU;
        passo = 1.0;
    } else if quadro < ANDAR + ATACAR {
        // Parado, com a respiração e o recuo do tiro no primeiro quadro.
        coice = [1.0, 0.4, 0.0, 0.0][quadro - ANDAR];
    } else {
        queda = (quadro - ANDAR - ATACAR + 1) as f32 / CAIR as f32;
    }
    let mut m = Montagem { ossos: Vec::new() };
    let quadril = [0.0, 0.0, 22.0 - passo * fase.cos().abs() * 1.0 - (1.0 - passo) * 0.6];
    let peito = haste(quadril, 13.0, 0.16 + 0.08 * passo - coice * 0.08, 0.0);
    let cabeca = haste(peito, 9.0, 0.22, 0.0);
    for lado in [-1.0f32, 1.0] {
        let f = fase + if lado > 0.0 { 0.0 } else { PI };
        let coxa = passo * f.sin() * 0.62 + (1.0 - passo) * lado * 0.25;
        let joelho = 0.12 + passo * f.cos().max(0.0) * 0.95;
        let anca = soma(quadril, [lado * 3.0, 0.0, 0.0]);
        let j = soma(anca, vezes([lado * 0.12, coxa.sin(), -coxa.cos()], 10.8));
        let canela = coxa - joelho;
        let pe = soma(j, vezes([lado * 0.05, canela.sin(), -canela.cos()], 10.2));
        m.osso(anca, j, 3.6, 2.7, CALCA_H, 1.2);
        m.osso(j, pe, 2.9, 2.1, COURO, 0.8);
        m.osso(pe, soma(pe, [lado * 0.5, 4.0, -0.5]), 2.1, 1.6, COURO, 1.0);
        m.bola(soma(j, [0.0, 1.6, 0.0]), 2.1, METAL, 0.4);
        // Ombreiras
        let ombro = soma(peito, [lado * 6.8, 0.0, 1.6]);
        m.osso(ombro, soma(ombro, [lado * 2.0, 0.0, -1.6]), 3.6, 2.8, METAL, 0.8);
        m.osso(soma(ombro, [lado * 1.0, 0.0, 2.6]), soma(ombro, [lado * 3.6, 0.0, 5.2]), 1.1, 0.3, METAL, 0.8);
        // Braços segurando a besta à frente
        let mao = soma(peito, if lado > 0.0 { [2.2, 7.0 - coice * 1.5, -2.6] } else { [-0.8, 12.0 - coice * 1.5, -2.0] });
        let cotovelo = soma(vezes(soma(ombro, mao), 0.5), [lado * 2.6, -1.0, -3.0]);
        m.osso(ombro, cotovelo, 2.7, 2.2, COURO, 1.0);
        m.osso(cotovelo, mao, 2.4, 1.8, COURO, 1.0);
        m.bola(mao, 1.9, METAL, 0.5);
    }
    m.osso(quadril, peito, 4.6, 5.8, COURO, 2.0);
    m.osso(soma(peito, [-4.5, 0.0, 0.6]), soma(peito, [4.5, 0.0, 0.6]), 3.6, 3.6, COURO, 2.0);
    m.osso(soma(quadril, [-3.6, 0.6, 1.2]), soma(quadril, [3.6, 0.6, 1.2]), 3.9, 3.9, MADEIRA, 0.8);
    m.bola(soma(quadril, [0.0, 4.8, 1.4]), 1.5, METAL, 0.4);
    // Capuz e rosto na penumbra, com olhos acesos
    m.osso(soma(cabeca, [0.0, -0.9, 0.7]), soma(cabeca, [0.0, -3.2, 2.2]), 5.0, 2.6, CAPA, 1.5);
    m.osso(soma(cabeca, [0.0, 0.8, 3.0]), soma(cabeca, [0.0, 3.4, 2.2]), 3.4, 2.2, CAPA, 1.5);
    m.osso(soma(cabeca, [0.0, -1.0, -3.0]), soma(peito, [0.0, -0.6, 2.4]), 4.6, 5.6, CACHECOL, 1.0);
    m.osso(soma(cabeca, [0.0, 2.2, -0.8]), soma(cabeca, [0.0, 2.4, -2.0]), 2.9, 2.2, CALCA_H, 0.6);
    for lado in [-1.0f32, 1.0] {
        m.bola(soma(cabeca, [lado * 1.3, 4.8, -0.5]), 0.55, BRILHO, 0.2);
    }
    // Capa: tiras que descem das costas e balançam
    let onda = passo * (fase * 2.0).sin() * 1.2;
    for i in -3i32..=3 {
        let x = i as f32 * 1.75;
        let topo = soma(peito, [x * 0.9, -4.4, 1.5]);
        let meio = soma(quadril, [x * 1.25, -6.6 - passo * 2.0 + onda * 0.4, 1.0]);
        let ponta = [x * 1.55, -8.4 - passo * 5.0 + onda + (i as f32 * 2.0).sin(), 5.0 + (i * i % 3) as f32 * 1.4 + passo * 2.0];
        m.osso(topo, meio, 1.9, 1.7, CAPA, 1.6);
        m.osso(meio, ponta, 1.7, 1.0, CAPA, 1.6);
    }
    m.osso(soma(peito, [2.0, -4.0, 3.0]), soma(peito, [5.0, -11.0 - passo * 3.0, 1.0 + onda]), 1.6, 0.7, CACHECOL, 1.0);
    // Besta: coronha, arco e virote incandescente
    let base = soma(peito, [0.8, 4.0 - coice * 2.0, -2.0]);
    let bico = soma(base, [0.0, 14.5, 0.8]);
    m.osso(base, bico, 1.5, 1.1, MADEIRA, 0.5);
    for lado in [-1.0f32, 1.0] {
        let meio = soma(bico, [lado * 5.0, -1.6, 0.4]);
        m.osso(bico, meio, 1.1, 0.9, METAL, 0.5);
        m.osso(meio, soma(meio, [lado * 3.4, -3.4, 0.0]), 0.9, 0.5, METAL, 0.5);
    }
    if coice < 0.5 && queda == 0.0 {
        m.osso(soma(base, [0.0, 7.0, 1.7]), soma(bico, [0.0, 2.6, 1.0]), 0.6, 0.6, BRILHO, 0.2);
    }
    cair(&mut m.ossos, queda, -1.0);
    m.ossos
}

/// Tomba o corpo girando em torno dos pés e o apoia no chão.
fn cair(ossos: &mut [Osso], queda: f32, sentido: f32) {
    let ang = sentido * (PI / 2.0 - 0.06) * queda * queda.sqrt();
    let (s, c) = ang.sin_cos();
    let gira = |p: V| [p[0], p[1] * c + p[2] * s, p[2] * c - p[1] * s];
    let mut menor = f32::MAX;
    for o in ossos.iter_mut() {
        o.a = gira(o.a);
        o.b = gira(o.b);
        // No fim da queda os membros assentam no chão.
        if queda > 0.6 {
            let k = (queda - 0.6) / 0.4 * 0.45;
            o.a[2] = mistura(o.a[2], o.ra, k);
            o.b[2] = mistura(o.b[2], o.rb, k);
        }
        menor = menor.min(o.a[2] - o.ra).min(o.b[2] - o.rb);
    }
    // O corpo caído fica centrado no ponto da morte.
    let recuo = -sentido * 14.0 * queda;
    for o in ossos.iter_mut() {
        o.a = soma(o.a, [0.0, recuo, -menor]);
        o.b = soma(o.b, [0.0, recuo, -menor]);
    }
}

// ---------- renderização ----------

struct Sprite { ox: i32, oy: i32, l: usize, a: usize, px: Vec<u8> }

const LUZ: V = [-0.50, 0.38, 0.78];
const CONTRA: V = [0.55, -0.75, 0.35];
const RAIO: V = [0.0, -COS, -SEN];

fn preparar(ossos: Vec<Osso>, dir: usize, zumbi: bool, sem: f32) -> (Modelo, V, V) {
    let ang = dir as f32 / DIRECOES as f32 * TAU;
    let frente = [ang.cos(), ang.sin(), 0.0];
    let direita = [-ang.sin(), ang.cos(), 0.0];
    let leva = |p: V| [direita[0] * p[0] + frente[0] * p[1], direita[1] * p[0] + frente[1] * p[1], p[2]];
    let ossos: Vec<Osso> = ossos.into_iter().map(|o| Osso { a: leva(o.a), b: leva(o.b), ..o }).collect();
    let n = ossos.len() as f32 * 2.0;
    let centro = vezes(ossos.iter().fold([0.0; 3], |s, o| soma(s, soma(o.a, o.b))), 1.0 / n);
    let raio = ossos.iter().flat_map(|o| [tam(sub(o.a, centro)) + o.ra, tam(sub(o.b, centro)) + o.rb]).fold(0.0, f32::max) + 1.0;
    (Modelo { ossos, zumbi, centro, raio, sem }, direita, frente)
}

/// Devolve (material, tom 0..1, opacidade) do que o raio encontra.
fn sombrear(m: &Modelo, direita: V, frente: V, sx: f32, sy: f32) -> Option<(u8, f32, f32)> {
    let cima = [0.0, -SEN, COS];
    let local = |p: V| [esc(p, direita), esc(p, frente), p[2]];
    let origem = soma(soma([sx, 0.0, 0.0], vezes(cima, sy)), vezes(RAIO, -120.0));
    // O raio encontra o chão (z = 0) aqui:
    let t_chao = origem[2] / SEN;
    // Descarta logo os raios que passam longe da esfera envolvente.
    let oc = sub(m.centro, origem);
    let ao_longo = esc(oc, RAIO);
    let perto2 = esc(oc, oc) - ao_longo * ao_longo;
    if perto2 < m.raio * m.raio {
        let meia = (m.raio * m.raio - perto2).sqrt();
        let mut t = (ao_longo - meia).max(0.0);
        let fim = (ao_longo + meia).min(t_chao);
        for _ in 0..70 {
            let p = soma(origem, vezes(RAIO, t));
            let d = m.dist_fina(p, local(p));
            if d < 0.06 {
                return Some(iluminar(m, p, local));
            }
            t += d * 0.8;
            if t > fim {
                break;
            }
        }
    }
    let p = soma(origem, vezes(RAIO, t_chao));
    let escuro = 1.0 - luz_direta(m, p, norm(LUZ), 10.0);
    let contato = (1.0 - m.dist(p).0 / 6.0).clamp(0.0, 1.0);
    let o = (escuro * 0.55 + contato * contato * 0.45) * suave(44.0, 22.0, tam(p));
    (o > 0.07).then_some((SOMBRA, 0.0, o.min(0.8)))
}

fn luz_direta(m: &Modelo, p: V, luz: V, dureza: f32) -> f32 {
    let (mut t, mut r) = (0.8, 1.0f32);
    for _ in 0..28 {
        let d = m.dist(soma(p, vezes(luz, t))).0;
        if d < 0.05 {
            return 0.0;
        }
        r = r.min(dureza * d / t);
        t += d.max(0.4);
        if t > 70.0 {
            break;
        }
    }
    r.clamp(0.0, 1.0)
}

fn iluminar(m: &Modelo, p: V, local: impl Fn(V) -> V) -> (u8, f32, f32) {
    let e = 0.22;
    let amostra = |k: V| vezes(k, m.dist_fina(soma(p, vezes(k, e)), local(soma(p, vezes(k, e)))));
    let n = norm(soma(
        soma(amostra([1.0, -1.0, -1.0]), amostra([-1.0, -1.0, 1.0])),
        soma(amostra([-1.0, 1.0, -1.0]), amostra([1.0, 1.0, 1.0])),
    ));
    let (_, mut mat) = m.dist(p);
    if mat == BRILHO {
        return (BRILHO, 0.95, 1.0);
    }
    let q = soma(local(p), [m.sem, 0.0, 0.0]);
    let mancha = ruido(vezes(q, 0.32)) * 0.65 + ruido(vezes(q, 0.9)) * 0.35;
    let mut tinta = 0.82 + 0.36 * ruido(vezes(q, 1.1));
    if m.zumbi {
        let rasgo = ruido(vezes(soma(q, [40.0, 7.0, 3.0]), 0.42));
        if mat == CAMISA && rasgo > 0.66 {
            mat = PELE;
            tinta *= 0.8;
        }
        if (mat == CAMISA || mat == PELE || mat == CALCA) && mancha > 0.685 {
            mat = SANGUE;
            tinta *= 0.9;
        }
    }
    let luz = norm(LUZ);
    let direta = esc(n, luz).max(0.0);
    let direta = if direta > 0.0 { direta * luz_direta(m, soma(p, vezes(n, 0.4)), luz, 7.0) } else { 0.0 };
    let mut oclusao = 1.0;
    for (h, peso) in [(1.2, 0.3), (3.0, 0.14)] {
        oclusao -= (h - m.dist(soma(p, vezes(n, h))).0).max(0.0) * peso;
    }
    let oclusao = oclusao.clamp(0.15, 1.0);
    let ceu = 0.5 + 0.5 * n[2];
    let borda = (1.0 + esc(n, RAIO)).clamp(0.0, 1.0).powi(2) * esc(n, norm(CONTRA)).max(0.0);
    let meio = norm(sub(luz, RAIO));
    let polido = if !m.zumbi && mat == METAL { 1.3 } else if m.zumbi && mat == SANGUE { 0.7 } else { 0.16 };
    let especular = esc(n, meio).max(0.0).powi(22) * polido * direta;
    let v = (0.17 * ceu * oclusao + 0.74 * direta * (0.5 + 0.5 * oclusao)) * tinta + borda * 0.75 * oclusao + especular * 0.6;
    (mat, v.clamp(0.0, 1.0).powf(0.8), 1.0)
}

fn renderizar(ossos: Vec<Osso>, dir: usize, zumbi: bool, sem: f32, escala: f32) -> Sprite {
    let (m, direita, frente) = preparar(ossos, dir, zumbi, sem);
    let (l, a, cx, cy) = ((200.0 * escala) as i32, (140.0 * escala) as i32, (88.0 * escala) as i32, (88.0 * escala) as i32);
    let z = ZOOM * escala;
    let mut px = vec![0u8; (l * a * 2) as usize];
    for y in 0..a {
        for x in 0..l {
            let (mut votos, mut tons, mut opaco) = ([0.0f32; 8], [0.0f32; 8], 0.0);
            for s in 0..AMOSTRAS * AMOSTRAS {
                let dx = ((s % AMOSTRAS) as f32 + 0.5) / AMOSTRAS as f32;
                let dy = ((s / AMOSTRAS) as f32 + 0.5) / AMOSTRAS as f32;
                let r = sombrear(&m, direita, frente, ((x - cx) as f32 + dx) / z, -((y - cy) as f32 + dy) / z);
                if let Some((mat, tom, o)) = r {
                    votos[mat as usize] += o * if mat == BRILHO { 2.5 } else { 1.0 };
                    tons[mat as usize] += tom * o * if mat == BRILHO { 2.5 } else { 1.0 };
                    opaco += o;
                }
            }
            if opaco > 0.0 {
                let mat = (0..8).max_by(|&i, &j| votos[i].total_cmp(&votos[j])).unwrap();
                let tom = (tons[mat] / votos[mat] * 31.0).round() as u8;
                let i = ((y * l + x) * 2) as usize;
                px[i] = mat as u8 * 32 + tom.min(31);
                px[i + 1] = (opaco / (AMOSTRAS * AMOSTRAS) as f32 * 255.0).round() as u8;
            }
        }
    }
    recortar(px, l as usize, a as usize, cx, cy)
}

fn recortar(px: Vec<u8>, l: usize, a: usize, cx: i32, cy: i32) -> Sprite {
    let (mut x0, mut x1, mut y0, mut y1) = (l, 0, a, 0);
    for y in 0..a {
        for x in 0..l {
            if px[(y * l + x) * 2 + 1] > 6 {
                x0 = x0.min(x);
                x1 = x1.max(x + 1);
                y0 = y0.min(y);
                y1 = y1.max(y + 1);
            }
        }
    }
    assert!(x0 > 0 && y0 > 0 && x1 < l && y1 < a, "sprite cortado: {x0} {x1} {y0} {y1}");
    let mut saida = Vec::new();
    for y in y0..y1 {
        saida.extend_from_slice(&px[(y * l + x0) * 2..(y * l + x1) * 2]);
    }
    Sprite { ox: x0 as i32 - cx, oy: y0 as i32 - cy, l: x1 - x0, a: y1 - y0, px: saida }
}

/// Poça de sangue: mancha plana com respingos.
fn poca(s: i32) -> Sprite {
    let (l, a) = (110i32, 80i32);
    let mut px = vec![0u8; (l * a * 2) as usize];
    let gotas: Vec<(f32, f32, f32)> = (0..16)
        .map(|i| {
            let ang = sorte(i, s, 1) * TAU;
            let d = 8.0 + sorte(i, s, 2) * 16.0;
            (ang.cos() * d, ang.sin() * d, 0.8 + sorte(i, s, 3) * 2.2)
        })
        .collect();
    for y in 0..a {
        for x in 0..l {
            let (u, v) = ((x - 55) as f32 / ZOOM, (y - 40) as f32 / (ZOOM * SEN));
            let n = ruido([u * 0.17 + 30.0 * s as f32, v * 0.17, 0.0]);
            let mut d = (u * u + v * v).sqrt() - 5.0 - n * 13.0;
            for g in &gotas {
                d = uniao(d, ((u - g.0).powi(2) + (v - g.1).powi(2)).sqrt() - g.2, 2.0);
            }
            let o = suave(0.8, -1.2, d) * 0.82;
            let brilho = suave(0.62, 0.75, ruido([u * 0.35 + 9.0, v * 0.5, s as f32])) * 0.25;
            let i = ((y * l + x) * 2) as usize;
            px[i] = SANGUE * 32 + (6.0 + 5.0 * n + brilho * 31.0) as u8;
            px[i + 1] = (o * 255.0) as u8;
        }
    }
    recortar(px, l as usize, a as usize, 55, 40)
}

/// Enfeites do chão: crânio, ossos e pedras.
fn enfeite(tipo: usize) -> Vec<Osso> {
    let mut m = Montagem { ossos: Vec::new() };
    match tipo {
        0 => {
            m.bola([0.0, 0.0, 3.0], 3.4, OSSO, 1.0);
            m.osso([0.0, 1.8, 1.8], [0.0, 3.4, 1.2], 2.2, 1.5, OSSO, 1.0);
            for l in [-1.0f32, 1.0] {
                m.bola([l * 1.4, 3.1, 3.3], 1.05, CABELO, 0.2);
            }
            m.osso([6.0, -3.0, 0.9], [13.0, 2.0, 0.9], 0.8, 0.8, OSSO, 0.8);
        }
        1 => {
            // Ossos longos cruzados, com as pontas mais grossas.
            for (a, b) in [([-7.0, -3.0, 0.8], [6.0, 3.0, 1.6]), ([-3.0, 5.0, 0.8], [4.0, -5.0, 0.9]), ([7.0, 6.0, 0.7], [11.0, 1.0, 0.7])] {
                m.osso(a, b, 0.75, 0.75, OSSO, 0.8);
                m.bola(a, 1.3, OSSO, 0.8);
                m.bola(b, 1.3, OSSO, 0.8);
            }
        }
        _ => {
            for i in 0..5 {
                let r = 1.4 + sorte(i, tipo as i32, 5) * 3.0;
                let x = sorte(i, tipo as i32, 6) * 22.0 - 11.0;
                let y = sorte(i, tipo as i32, 7) * 16.0 - 8.0;
                m.osso([x, y, r * 0.4], [x + r, y + r * 0.5, r * 0.5], r, r * 0.7, CALCA, 0.6);
            }
        }
    }
    m.ossos
}

// ---------- cores ----------

/// Rampa de 32 tons: escuro frio, cor plena no meio e luz quente no alto.
fn rampa(cor: [f32; 3], claro: [f32; 3]) -> Vec<[u8; 4]> {
    (0..32)
        .map(|i| {
            let t = i as f32 / 31.0;
            let mut c = [0u8; 4];
            for k in 0..3 {
                let frio = [0.030, 0.032, 0.048][k];
                let v = if t < 0.62 {
                    mistura(frio, cor[k], (t / 0.62).powf(1.15))
                } else {
                    mistura(cor[k], claro[k], (t - 0.62) / 0.38)
                };
                c[k] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            c[3] = 255;
            c
        })
        .collect()
}

fn hex(h: u32) -> [f32; 3] {
    [(h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0]
}

fn paletas() -> Vec<Vec<[u8; 4]>> {
    // sombra, pele, camisa, calça, cabelo, sangue, osso, brilho
    let zumbi = |pele, pele2, camisa, camisa2, calca, calca2, cabelo, olho, olho2| {
        [(0, 0), (pele, pele2), (camisa, camisa2), (calca, calca2), (cabelo, 0x8a7a68), (0x4c100d, 0xa8402e), (0xb0a284, 0xf4ead0), (olho, olho2)]
    };
    let conjuntos = [
        zumbi(0x6f7657, 0xc4c8a4, 0x6a4a35, 0xb99470, 0x3f4450, 0x8890a0, 0x2c2420, 0xd8a020, 0xfff0a0),
        zumbi(0x7c7869, 0xcfc9b4, 0x4b5548, 0x98a58e, 0x54402f, 0xa08468, 0x4a3626, 0xd05018, 0xffd080),
        zumbi(0x5d7064, 0xaac0aa, 0x6e6a60, 0xc4bca8, 0x46382e, 0x927c68, 0x1e1e22, 0xb8c830, 0xf4ffb0),
        zumbi(0x7f6c58, 0xccb89a, 0x5a2e2c, 0xb07468, 0x3a4038, 0x848c78, 0x54504a, 0xd8a020, 0xfff0a0),
        // herói: sombra, couro, capa, calça, madeira, cachecol, metal, brilho
        [(0, 0), (0x6b4a30, 0xd2a878), (0x262c3e, 0x707ea4), (0x2c2a30, 0x74707c), (0x74492a, 0xd89c60), (0x7c1616, 0xd8543c), (0x70757e, 0xe8ecf4), (0xff8a20, 0xfff2b8)],
        // enfeites do chão: a calça faz o papel de pedra
        [(0, 0), (0, 0), (0, 0), (0x5a5650, 0xa8a49a), (0x14100e, 0x2a2420), (0x5a0d0b, 0xb04034), (0x8e8268, 0xd8ccac), (0, 0)],
    ];
    conjuntos
        .iter()
        .map(|c| c.iter().flat_map(|&(a, b)| rampa(hex(a), hex(b))).collect())
        .collect()
}

// ---------- chão ----------

const CHAO_L: usize = 1024;
const CHAO_A: usize = 512;

/// Lajes irregulares com terra, rachaduras e musgo. O padrão se repete.
fn chao() -> Vec<u8> {
    const NX: i32 = 14;
    const NY: i32 = 10;
    let altura = |px: f32, py: f32| -> (f32, f32, f32) {
        let (u, v) = (px / CHAO_L as f32, py / CHAO_A as f32);
        let torto = ruido_ciclico(u, v, 28, 20, 3) - 0.5;
        let torto2 = ruido_ciclico(u, v, 28, 20, 4) - 0.5;
        let (x, y) = (u * NX as f32 + torto * 0.35, v * NY as f32 + torto2 * 0.35);
        let (mut d1, mut d2, mut qual) = (9.0f32, 9.0f32, 0.0);
        for j in -2..=2 {
            for i in -2..=2 {
                let (cx, cy) = (x.floor() as i32 + i, y.floor() as i32 + j);
                let (wx, wy) = (cx.rem_euclid(NX), cy.rem_euclid(NY));
                let dx = (cx as f32 + 0.5 + (sorte(wx, wy, 1) - 0.5) * 0.75 - x).abs();
                let dy = (cy as f32 + 0.5 + (sorte(wx, wy, 2) - 0.5) * 0.75 - y).abs();
                // Entre a distância reta e a de quadrado: lajes angulosas.
                let d = (dx * dx + dy * dy).sqrt() * 0.45 + dx.max(dy) * 0.55;
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    qual = sorte(wx, wy, 9);
                } else if d < d2 {
                    d2 = d;
                }
            }
        }
        let grao = ruido_ciclico(u, v, 340, 240, 5) * 0.5 + ruido_ciclico(u, v, 120, 84, 6) * 0.5;
        let laje = suave(0.03, 0.17, d2 - d1);
        let enterrada = suave(0.50, 0.72, ruido_ciclico(u, v, 6, 5, 12) * 0.7 + ruido_ciclico(u, v, 26, 20, 13) * 0.3);
        let laje = laje * (1.0 - enterrada);
        let r = ruido_ciclico(u, v, 44, 32, 7) * 0.6 + ruido_ciclico(u, v, 110, 80, 8) * 0.4;
        let racha = (1.0 - ((r - 0.5).abs() * 32.0).min(1.0)) * suave(0.55, 0.75, ruido_ciclico(u, v, 12, 9, 11));
        let h = laje * (4.2 + qual * 2.0) + grao * 1.5 - racha * laje * 0.9;
        (h, laje, qual)
    };
    let mut saida = Vec::with_capacity(CHAO_L * CHAO_A * 3);
    let luz = norm(LUZ);
    for y in 0..CHAO_A {
        for x in 0..CHAO_L {
            let (px, py) = (x as f32, y as f32);
            let (u, v) = (px / CHAO_L as f32, py / CHAO_A as f32);
            let (h, laje, qual) = altura(px, py);
            let hx = altura(px + 1.0, py).0 - altura(px - 1.0, py).0;
            let hy = altura(px, py + 1.0).0 - altura(px, py - 1.0).0;
            let n = norm([-hx * 0.5, -hy * 0.5 * SEN, 1.0]);
            let l = esc(n, luz).max(0.0) * 0.95 + 0.16;
            let sujeira = ruido_ciclico(u, v, 9, 7, 15) * 0.6 + ruido_ciclico(u, v, 40, 28, 16) * 0.4;
            let musgo = suave(0.56, 0.72, ruido_ciclico(u, v, 10, 8, 17) * 0.6 + ruido_ciclico(u, v, 70, 50, 18) * 0.4);
            let fundo = 0.55 + 0.45 * suave(0.0, 4.0, h);
            for k in 0..3 {
                let pedra = [0.36, 0.345, 0.34][k] * (0.72 + 0.5 * qual) * (0.75 + 0.45 * sujeira);
                let terra = [0.25, 0.195, 0.145][k] * (0.75 + 0.5 * sujeira);
                let verde = [0.19, 0.225, 0.12][k];
                let c = mistura(mistura(terra, pedra, laje), verde, musgo * 0.55);
                saida.push(((c * l * fundo).clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
    }
    saida
}

fn main() {
    let inicio = std::time::Instant::now();
    let amostra = std::env::args().nth(1);
    if let Some(caminho) = &amostra {
        // Folha de conferência ampliada: poucas poses, sem gerar o arquivo.
        folha(caminho);
        return;
    }
    let raiz = env!("CARGO_MANIFEST_DIR");
    // Ordem dos sprites: corpo 0, corpo 1, herói (direção, quadro); poças; enfeites.
    let personagens = 3 * DIRECOES * QUADROS;
    let total = personagens + 3 + 5;
    let proximo = AtomicUsize::new(0);
    let mut prontos: Vec<(usize, Sprite)> = std::thread::scope(|s| {
        let fios: Vec<_> = (0..std::thread::available_parallelism().map_or(4, |n| n.get()))
            .map(|_| {
                s.spawn(|| {
                    let mut feitos = Vec::new();
                    loop {
                        let i = proximo.fetch_add(1, Ordering::Relaxed);
                        if i >= total {
                            return feitos;
                        }
                        feitos.push((i, gerar(i, personagens)));
                    }
                })
            })
            .collect();
        fios.into_iter().flat_map(|f| f.join().unwrap()).collect()
    });
    prontos.sort_by_key(|p| p.0);

    let mut arq: Vec<u8> = b"ARTE".to_vec();
    let cores = paletas();
    let u32le = |a: &mut Vec<u8>, v: u32| a.extend_from_slice(&v.to_le_bytes());
    u32le(&mut arq, cores.len() as u32);
    u32le(&mut arq, prontos.len() as u32);
    for c in cores.iter().flatten() {
        arq.extend_from_slice(c);
    }
    arq.extend(chao());
    let mut posicao = 0u32;
    for (_, s) in &prontos {
        // Número da primeira linha do sprite na tabela de linhas.
        u32le(&mut arq, posicao);
        for v in [s.ox, s.oy, s.l as i32, s.a as i32] {
            arq.extend_from_slice(&(v as i16).to_le_bytes());
        }
        posicao += s.a as u32;
    }
    // Cada linha guarda só o trecho entre o primeiro e o último pixel visível.
    let mut pixels = Vec::new();
    for (_, s) in &prontos {
        for linha in s.px.chunks_exact(s.l * 2) {
            let visivel = |x: &usize| linha[x * 2 + 1] > 0;
            let x0 = (0..s.l).find(visivel).unwrap_or(0);
            let x1 = (0..s.l).rfind(visivel).map_or(x0, |x| x + 1);
            u32le(&mut arq, (pixels.len() / 2) as u32);
            arq.extend_from_slice(&(x0 as u16).to_le_bytes());
            arq.extend_from_slice(&((x1 - x0) as u16).to_le_bytes());
            pixels.extend_from_slice(&linha[x0 * 2..x1 * 2]);
        }
    }
    arq.extend_from_slice(&pixels);
    std::fs::write(format!("{raiz}/../web/arte.bin"), &arq).unwrap();
    println!("{} sprites, {} bytes, {:.1} s", prontos.len(), arq.len(), inicio.elapsed().as_secs_f32());
}

fn gerar(i: usize, personagens: usize) -> Sprite {
    if i < personagens {
        let (quem, dir, quadro) = (i / (DIRECOES * QUADROS), i / QUADROS % DIRECOES, i % QUADROS);
        let ossos = if quem == 2 { pose_heroi(quadro) } else { pose_zumbi(quem, quadro) };
        renderizar(ossos, dir, quem != 2, 17.0 * quem as f32, 1.0)
    } else if i < personagens + 3 {
        poca((i - personagens) as i32)
    } else {
        renderizar(enfeite(i - personagens - 3), i * 5 % 16, false, 0.0, 1.0)
    }
}

fn folha(caminho: &str) {
    let (l, a) = (1500usize, 1060usize);
    let mut tela = vec![[0.13f32, 0.125, 0.12]; l * a];
    let cores = paletas();
    let mut colar = |s: &Sprite, cor: &[[u8; 4]], cx: i32, cy: i32| {
        for y in 0..s.a as i32 {
            for x in 0..s.l as i32 {
                let i = (y as usize * s.l + x as usize) * 2;
                let (tx, ty) = (cx + s.ox + x, cy + s.oy + y);
                if tx < 0 || ty < 0 || tx >= l as i32 || ty >= a as i32 { continue; }
                let o = s.px[i + 1] as f32 / 255.0;
                let d = &mut tela[ty as usize * l + tx as usize];
                for k in 0..3 { d[k] = mistura(d[k], cor[s.px[i] as usize][k] as f32 / 255.0, o); }
            }
        }
    };
    std::thread::scope(|e| {
        let mut fila = Vec::new();
        for (n, &(quem, dir, quadro)) in [(0, 3, 0), (0, 6, 2), (1, 4, 4), (1, 1, 9), (2, 4, 1), (2, 2, 10), (2, 11, 3), (0, 12, 9), (0, 4, 17), (2, 3, 17)].iter().enumerate() {
            fila.push((n, quem, e.spawn(move || {
                let o = if quem == 2 { pose_heroi(quadro) } else { pose_zumbi(quem, quadro) };
                renderizar(o, dir, quem != 2, 17.0 * quem as f32, 3.0)
            })));
        }
        for (n, quem, f) in fila {
            let s = f.join().unwrap();
            colar(&s, &cores[if quem == 2 { 4 } else { n % 4 }], 150 + (n as i32 % 5) * 300, 290 + (n as i32 / 5) * 390);
        }
        for d in 0..16 {
            let s = renderizar(pose_zumbi(d % 2, d % 8), d, true, 17.0 * (d % 2) as f32, 1.0);
            colar(&s, &cores[d % 4], 60 + d as i32 * 90, 850);
            let s = renderizar(pose_heroi(d % 8), d, false, 34.0, 1.0);
            colar(&s, &cores[4], 60 + d as i32 * 90, 980);
        }
    });
    let mut ppm = format!("P6 {l} {a} 255\n").into_bytes();
    ppm.extend(tela.iter().flatten().map(|v| (v * 255.0) as u8));
    std::fs::write(caminho, ppm).unwrap();
}
