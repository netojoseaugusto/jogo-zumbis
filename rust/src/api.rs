//! Funções exportadas para o JavaScript. Documentadas em API.md.

use crate::desenho::{self, ALTURA, LARGURA};
use crate::simulacao::{Jogo, Modo};
use crate::visual::{Arte, Visual};
use std::cell::RefCell;

struct Partida {
    jogo: Jogo,
    buffer: Vec<u32>,
    arquivo: Vec<u8>,
    visual: Option<Visual>,
}

thread_local! {
    static PARTIDA: RefCell<Partida> = RefCell::new(Partida {
        jogo: Jogo::novo(0, Modo::Jogo, 0),
        buffer: vec![0; LARGURA * ALTURA],
        arquivo: Vec::new(),
        visual: None,
    });
}

fn ler<T>(f: impl FnOnce(&Partida) -> T) -> T {
    PARTIDA.with_borrow(f)
}

/// modo 0 = jogo; qualquer outro valor = teste com `quantidade` zumbis.
#[unsafe(no_mangle)]
pub extern "C" fn iniciar(semente: u32, modo: u32, quantidade: u32) {
    let modo = if modo == 0 { Modo::Jogo } else { Modo::Teste };
    PARTIDA.with_borrow_mut(|p| {
        p.jogo = Jogo::novo(semente, modo, quantidade);
        if let Some(v) = &mut p.visual {
            v.reiniciar();
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn atualizar(entrada: u32) {
    PARTIDA.with_borrow_mut(|p| p.jogo.atualizar(entrada));
}

#[unsafe(no_mangle)]
pub extern "C" fn desenhar() {
    PARTIDA.with_borrow_mut(|p| match &mut p.visual {
        Some(v) => v.desenhar(&p.jogo, &mut p.buffer),
        None => desenho::desenhar(&p.jogo, &mut p.buffer),
    });
}

/// Reserva espaço para o JavaScript copiar o arquivo arte.bin.
#[unsafe(no_mangle)]
pub extern "C" fn reservar_arte(bytes: u32) -> *mut u8 {
    PARTIDA.with_borrow_mut(|p| {
        p.arquivo = vec![0; bytes as usize];
        p.arquivo.as_mut_ptr()
    })
}

/// Lê a arte copiada e liga o visual sombrio. Devolve 1 se deu certo; senão 0,
/// e o desenho continua com quadrados.
#[unsafe(no_mangle)]
pub extern "C" fn usar_arte() -> u32 {
    PARTIDA.with_borrow_mut(|p| {
        let arquivo = std::mem::take(&mut p.arquivo);
        p.visual = Arte::ler(&arquivo).map(Visual::novo);
        p.visual.is_some() as u32
    })
}

/// Avança as animações; chamar uma vez depois de cada atualizar(). Com
/// quadrados, não faz nada.
#[unsafe(no_mangle)]
pub extern "C" fn animar() {
    PARTIDA.with_borrow_mut(|p| {
        if let Some(v) = &mut p.visual {
            v.animar(&p.jogo);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn ponteiro_buffer() -> *const u32 {
    ler(|p| p.buffer.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn vida() -> i32 {
    ler(|p| p.jogo.vida)
}

#[unsafe(no_mangle)]
pub extern "C" fn pontuacao() -> u32 {
    ler(|p| p.jogo.pontos)
}

/// 0 = jogando; 1 = fim de jogo.
#[unsafe(no_mangle)]
pub extern "C" fn estado() -> u32 {
    ler(|p| p.jogo.fim as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn passos() -> u32 {
    ler(|p| p.jogo.passos)
}

#[unsafe(no_mangle)]
pub extern "C" fn onda() -> u32 {
    ler(|p| p.jogo.onda())
}

#[unsafe(no_mangle)]
pub extern "C" fn quantidade_zumbis() -> u32 {
    ler(|p| p.jogo.zumbis.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn hash_estado() -> u32 {
    ler(|p| p.jogo.hash())
}
