//! Desenha o estado num buffer RGBA. Não altera a simulação.

use crate::simulacao::Jogo;

pub const LARGURA: usize = 960;
pub const ALTURA: usize = 540;
pub const ESPACO_LINHAS: i32 = 64;

// Cada pixel é um u32 little-endian: 0xAABBGGRR vira os bytes R, G, B, A.
pub const COR_FUNDO: u32 = 0xFF20_1818;
pub const COR_LINHA: u32 = 0xFF30_2626;
pub const COR_ZUMBI: u32 = 0xFF40_B040;
pub const COR_TIRO: u32 = 0xFF00_E0FF;
pub const COR_JOGADOR: u32 = 0xFFFF_FFFF;

pub const LADO_ZUMBI: i32 = 14;
pub const LADO_TIRO: i32 = 6;
pub const LADO_JOGADOR: i32 = 20;

pub fn desenhar(jogo: &Jogo, buffer: &mut [u32]) {
    // Canto superior esquerdo da tela, em coordenadas inteiras do mapa.
    let cam_x = jogo.x.floor() as i32 - LARGURA as i32 / 2;
    let cam_y = jogo.y.floor() as i32 - ALTURA as i32 / 2;

    desenhar_fundo(buffer, cam_x, cam_y);
    for z in &jogo.zumbis {
        quadrado(buffer, cam_x, cam_y, z.x, z.y, LADO_ZUMBI, COR_ZUMBI);
    }
    for t in &jogo.tiros {
        quadrado(buffer, cam_x, cam_y, t.x, t.y, LADO_TIRO, COR_TIRO);
    }
    quadrado(buffer, cam_x, cam_y, jogo.x, jogo.y, LADO_JOGADOR, COR_JOGADOR);
}

/// Fundo com linhas fixas no mapa, para que o movimento seja perceptível.
fn desenhar_fundo(buffer: &mut [u32], cam_x: i32, cam_y: i32) {
    for (y, linha) in buffer.chunks_exact_mut(LARGURA).enumerate() {
        if (y as i32 + cam_y).rem_euclid(ESPACO_LINHAS) == 0 {
            linha.fill(COR_LINHA);
            continue;
        }
        linha.fill(COR_FUNDO);
        let mut x = (-cam_x).rem_euclid(ESPACO_LINHAS) as usize;
        while x < LARGURA {
            linha[x] = COR_LINHA;
            x += ESPACO_LINHAS as usize;
        }
    }
}

/// Quadrado centrado em (x, y) do mapa, recortado nas bordas da tela.
fn quadrado(buffer: &mut [u32], cam_x: i32, cam_y: i32, x: f32, y: f32, lado: i32, cor: u32) {
    let esquerda = x.floor() as i32 - cam_x - lado / 2;
    let topo = y.floor() as i32 - cam_y - lado / 2;
    let x0 = esquerda.max(0);
    let x1 = (esquerda + lado).min(LARGURA as i32);
    let y0 = topo.max(0);
    let y1 = (topo + lado).min(ALTURA as i32);
    if x0 >= x1 {
        return;
    }
    for py in y0..y1 {
        let base = py as usize * LARGURA;
        buffer[base + x0 as usize..base + x1 as usize].fill(cor);
    }
}
