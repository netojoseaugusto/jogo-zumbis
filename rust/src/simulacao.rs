//! Regras do jogo. Um passo equivale a 1/60 s; velocidades em pixels por passo.

use crate::aleatorio::Pcg32;
use crate::grade::{Grade, celula};

pub const VELOCIDADE_JOGADOR: f32 = 2.5;
pub const DIAGONAL: f32 = 0.70710677;
pub const VIDA_INICIAL: i32 = 100;

pub const VELOCIDADE_ZUMBI: f32 = 1.5;
pub const DIAMETRO_ZUMBI: f32 = 16.0;
/// Fração da sobreposição corrigida por zumbi e por vizinho em cada passo.
pub const FORCA_EMPURRAO: f32 = 0.25;
/// Limite do empurrão em cada eixo por passo.
pub const EMPURRAO_MAXIMO: f32 = 4.0;
/// Um vizinho à frente mais perto que isto impede o zumbi de andar.
pub const DISTANCIA_BLOQUEIO: f32 = 14.0;
/// O zumbi para de andar a esta distância do jogador.
pub const DISTANCIA_PARADA: f32 = 16.0;

pub const DISTANCIA_CONTATO: f32 = 18.0;
pub const DANO_CONTATO: i32 = 10;
pub const PASSOS_INVULNERAVEL: u32 = 30;

pub const ALCANCE_ARMA: f32 = 320.0;
pub const PASSOS_RECARGA: u32 = 10;
pub const VELOCIDADE_TIRO: f32 = 10.0;
pub const PASSOS_TIRO: u32 = 40;
pub const DISTANCIA_ACERTO: f32 = 11.0;
pub const PONTOS_POR_ZUMBI: u32 = 10;

pub const PASSOS_POR_ONDA: u32 = 1800;
pub const PASSOS_ENTRE_GRUPOS: u32 = 30;
pub const MAXIMO_ZUMBIS_JOGO: usize = 5000;
pub const RAIO_MIN_JOGO: i32 = 560;
pub const RAIO_MAX_JOGO: i32 = 640;

pub const MAXIMO_ZUMBIS_TESTE: u32 = 100_000;
pub const RAIO_MIN_TESTE: i32 = 160;

pub const CIMA: u32 = 1;
pub const BAIXO: u32 = 2;
pub const ESQUERDA: u32 = 4;
pub const DIREITA: u32 = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo {
    Jogo,
    Teste,
}

#[derive(Clone, Copy)]
pub struct Zumbi {
    pub x: f32,
    pub y: f32,
    /// Verdadeiro apenas entre o acerto e o fim do mesmo passo.
    pub morto: bool,
}

#[derive(Clone, Copy)]
pub struct Tiro {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub passos: u32,
}

pub struct Jogo {
    pub modo: Modo,
    pub passos: u32,
    pub fim: bool,
    pub vida: i32,
    pub pontos: u32,
    pub recarga: u32,
    pub invulneravel: u32,
    pub x: f32,
    pub y: f32,
    pub sorteio: Pcg32,
    pub zumbis: Vec<Zumbi>,
    pub tiros: Vec<Tiro>,
    /// Índices (na lista antes da retirada) dos zumbis mortos no último passo.
    /// Só o desenho usa este campo e o próximo; eles não entram no hash.
    pub mortos: Vec<u32>,
    /// Direção do último disparo.
    pub mira: (f32, f32),
    raio_min: i32,
    raio_max: i32,
    grade: Grade,
    /// Posições calculadas em `mover_zumbis`, aplicadas só no final da fase.
    novas: Vec<(f32, f32)>,
}

impl Jogo {
    pub fn novo(semente: u32, modo: Modo, quantidade: u32) -> Jogo {
        let quantidade = quantidade.clamp(1, MAXIMO_ZUMBIS_TESTE);
        let (raio_min, raio_max) = match modo {
            Modo::Jogo => (RAIO_MIN_JOGO, RAIO_MAX_JOGO),
            // A área cresce com a quantidade, mantendo a densidade inicial.
            Modo::Teste => (RAIO_MIN_TESTE, RAIO_MIN_TESTE + (quantidade * 200).isqrt() as i32),
        };
        let mut jogo = Jogo {
            modo,
            passos: 0,
            fim: false,
            vida: VIDA_INICIAL,
            pontos: 0,
            recarga: 0,
            invulneravel: 0,
            x: 0.0,
            y: 0.0,
            sorteio: Pcg32::novo(semente),
            zumbis: Vec::new(),
            tiros: Vec::new(),
            mortos: Vec::new(),
            mira: (0.0, 1.0),
            raio_min,
            raio_max,
            grade: Grade::nova(),
            novas: Vec::new(),
        };
        if modo == Modo::Teste {
            for _ in 0..quantidade {
                let z = jogo.sortear_zumbi();
                jogo.zumbis.push(z);
            }
        }
        jogo
    }

    pub fn onda(&self) -> u32 {
        1 + self.passos / PASSOS_POR_ONDA
    }

    /// Avança um passo. A ordem das fases faz parte da especificação.
    pub fn atualizar(&mut self, entrada: u32) {
        self.mortos.clear();
        if self.fim {
            return;
        }
        self.mover_jogador(entrada);
        self.criar_onda();
        self.grade.montar(&self.zumbis);
        self.atirar();
        self.mover_tiros();
        self.causar_dano();
        self.mover_zumbis();
        self.retirar_mortos();
        self.passos += 1;
    }

    fn mover_jogador(&mut self, entrada: u32) {
        let ligado = |bit: u32| if entrada & bit != 0 { 1.0 } else { 0.0 };
        let dx: f32 = ligado(DIREITA) - ligado(ESQUERDA);
        let dy: f32 = ligado(BAIXO) - ligado(CIMA);
        let mut passo = VELOCIDADE_JOGADOR;
        if dx != 0.0 && dy != 0.0 {
            passo *= DIAGONAL;
        }
        self.x += dx * passo;
        self.y += dy * passo;
    }

    fn criar_onda(&mut self) {
        if self.modo == Modo::Teste || self.passos % PASSOS_ENTRE_GRUPOS != 0 {
            return;
        }
        for _ in 0..self.onda() {
            if self.zumbis.len() < MAXIMO_ZUMBIS_JOGO {
                let z = self.sortear_zumbi();
                self.zumbis.push(z);
            }
        }
    }

    /// Sorteia pontos inteiros num quadrado até um deles cair no anel em volta
    /// do jogador. Dispensa seno e cosseno.
    fn sortear_zumbi(&mut self) -> Zumbi {
        let lado = (2 * self.raio_max + 1) as u32;
        loop {
            let dx = self.sorteio.ate(lado) as i32 - self.raio_max;
            let dy = self.sorteio.ate(lado) as i32 - self.raio_max;
            let d2 = dx * dx + dy * dy;
            if d2 >= self.raio_min * self.raio_min && d2 <= self.raio_max * self.raio_max {
                return Zumbi { x: self.x + dx as f32, y: self.y + dy as f32, morto: false };
            }
        }
    }

    fn atirar(&mut self) {
        if self.recarga > 0 {
            self.recarga -= 1;
        }
        if self.recarga > 0 {
            return;
        }
        if let Some(alvo) = self.grade.mais_proximo(&self.zumbis, self.x, self.y, ALCANCE_ARMA) {
            let dx = self.zumbis[alvo].x - self.x;
            let dy = self.zumbis[alvo].y - self.y;
            let d2 = dx * dx + dy * dy;
            let (mut vx, mut vy) = (VELOCIDADE_TIRO, 0.0);
            if d2 > 0.0 {
                let d = d2.sqrt();
                vx = dx / d * VELOCIDADE_TIRO;
                vy = dy / d * VELOCIDADE_TIRO;
            }
            self.tiros.push(Tiro { x: self.x, y: self.y, vx, vy, passos: PASSOS_TIRO });
            self.mira = (vx, vy);
            self.recarga = PASSOS_RECARGA;
        }
    }

    fn mover_tiros(&mut self) {
        let mut mantidos = 0;
        for i in 0..self.tiros.len() {
            let mut t = self.tiros[i];
            t.x += t.vx;
            t.y += t.vy;
            t.passos -= 1;
            if let Some(alvo) = self.grade.mais_proximo(&self.zumbis, t.x, t.y, DISTANCIA_ACERTO) {
                self.zumbis[alvo].morto = true;
                self.pontos += PONTOS_POR_ZUMBI;
            } else if t.passos > 0 {
                self.tiros[mantidos] = t;
                mantidos += 1;
            }
        }
        self.tiros.truncate(mantidos);
    }

    fn causar_dano(&mut self) {
        if self.invulneravel > 0 {
            self.invulneravel -= 1;
        }
        if self.invulneravel > 0 {
            return;
        }
        if self.grade.mais_proximo(&self.zumbis, self.x, self.y, DISTANCIA_CONTATO).is_some() {
            self.invulneravel = PASSOS_INVULNERAVEL;
            if self.modo == Modo::Jogo {
                self.vida -= DANO_CONTATO;
                self.fim = self.vida <= 0;
            }
        }
    }

    /// Todos leem as posições do início da fase; as novas entram só no final.
    fn mover_zumbis(&mut self) {
        self.novas.clear();
        for i in 0..self.zumbis.len() {
            let z = self.zumbis[i];
            let dx = self.x - z.x;
            let dy = self.y - z.y;
            let d2 = dx * dx + dy * dy;
            let vizinhos = examinar_vizinhos(&self.grade, &self.zumbis, i, dx, dy);
            let mut nx = z.x + vizinhos.ex;
            let mut ny = z.y + vizinhos.ey;
            if !vizinhos.bloqueado && d2 >= DISTANCIA_PARADA * DISTANCIA_PARADA {
                let d = d2.sqrt();
                nx += dx / d * VELOCIDADE_ZUMBI;
                ny += dy / d * VELOCIDADE_ZUMBI;
            }
            self.novas.push((nx, ny));
        }
        for (z, &(x, y)) in self.zumbis.iter_mut().zip(&self.novas) {
            z.x = x;
            z.y = y;
        }
    }

    fn retirar_mortos(&mut self) {
        for (i, z) in self.zumbis.iter().enumerate() {
            if z.morto {
                self.mortos.push(i as u32);
            }
        }
        if self.mortos.is_empty() {
            return;
        }
        match self.modo {
            Modo::Jogo => self.zumbis.retain(|z| !z.morto),
            Modo::Teste => {
                for k in 0..self.mortos.len() {
                    let novo = self.sortear_zumbi();
                    self.zumbis[self.mortos[k] as usize] = novo;
                }
            }
        }
    }

    /// FNV-1a de 32 bits sobre todo o estado que influencia os próximos passos.
    pub fn hash(&self) -> u32 {
        let mut h = Fnv(2166136261);
        h.u32(self.passos);
        h.u32(self.fim as u32);
        h.u32(self.vida as u32);
        h.u32(self.pontos);
        h.u32(self.recarga);
        h.u32(self.invulneravel);
        h.f32(self.x);
        h.f32(self.y);
        h.u32(self.sorteio.estado as u32);
        h.u32((self.sorteio.estado >> 32) as u32);
        h.u32(self.zumbis.len() as u32);
        for z in &self.zumbis {
            h.f32(z.x);
            h.f32(z.y);
        }
        h.u32(self.tiros.len() as u32);
        for t in &self.tiros {
            h.f32(t.x);
            h.f32(t.y);
            h.f32(t.vx);
            h.f32(t.vy);
            h.u32(t.passos);
        }
        h.0
    }
}

pub struct Vizinhos {
    /// Soma dos empurrões recebidos, já limitada.
    pub ex: f32,
    pub ey: f32,
    /// Há alguém logo à frente. Quem está bloqueado espera em vez de andar;
    /// sem isso, a pressão de milhares de zumbis comprimiria o centro.
    pub bloqueado: bool,
}

/// Examina os vizinhos sobrepostos ao zumbi `i`, que quer andar na direção
/// (alvo_x, alvo_y).
pub fn examinar_vizinhos(
    grade: &Grade,
    zumbis: &[Zumbi],
    i: usize,
    alvo_x: f32,
    alvo_y: f32,
) -> Vizinhos {
    let (x, y) = (zumbis[i].x, zumbis[i].y);
    let (cx, cy) = (celula(x), celula(y));
    let (mut ex, mut ey) = (0.0f32, 0.0f32);
    let mut bloqueado = false;
    for gy in cy - 1..=cy + 1 {
        for gx in cx - 1..=cx + 1 {
            for &j in grade.itens_da_celula(gx, gy) {
                let j = j as usize;
                if j == i {
                    continue;
                }
                let dx = x - zumbis[j].x;
                let dy = y - zumbis[j].y;
                let d2 = dx * dx + dy * dy;
                if d2 >= DIAMETRO_ZUMBI * DIAMETRO_ZUMBI {
                    continue;
                }
                // (dx, dy) aponta do vizinho para `i`: produto negativo = à frente.
                if d2 < DISTANCIA_BLOQUEIO * DISTANCIA_BLOQUEIO && dx * alvo_x + dy * alvo_y < 0.0 {
                    bloqueado = true;
                }
                if d2 > 0.0 {
                    let d = d2.sqrt();
                    let f = (DIAMETRO_ZUMBI - d) * FORCA_EMPURRAO / d;
                    ex += dx * f;
                    ey += dy * f;
                } else if i < j {
                    // Mesma posição: o de menor índice vai para a esquerda.
                    ex -= DIAMETRO_ZUMBI * FORCA_EMPURRAO;
                } else {
                    ex += DIAMETRO_ZUMBI * FORCA_EMPURRAO;
                }
            }
        }
    }
    Vizinhos {
        ex: ex.clamp(-EMPURRAO_MAXIMO, EMPURRAO_MAXIMO),
        ey: ey.clamp(-EMPURRAO_MAXIMO, EMPURRAO_MAXIMO),
        bloqueado,
    }
}

struct Fnv(u32);

impl Fnv {
    fn u32(&mut self, v: u32) {
        for byte in v.to_le_bytes() {
            self.0 = (self.0 ^ byte as u32).wrapping_mul(16777619);
        }
    }

    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }
}
