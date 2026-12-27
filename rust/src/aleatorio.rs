//! Gerador PCG32 (PCG-XSH-RR 64/32), igual à versão mínima em C de pcg-random.org.

const MULTIPLICADOR: u64 = 6364136223846793005;
/// Sequência 54, a mesma do exemplo oficial: (54 << 1) | 1.
const INCREMENTO: u64 = 109;

pub struct Pcg32 {
    pub estado: u64,
}

impl Pcg32 {
    pub fn novo(semente: u32) -> Pcg32 {
        let mut g = Pcg32 { estado: 0 };
        g.proximo();
        g.estado = g.estado.wrapping_add(semente as u64);
        g.proximo();
        g
    }

    pub fn proximo(&mut self) -> u32 {
        let antigo = self.estado;
        self.estado = antigo.wrapping_mul(MULTIPLICADOR).wrapping_add(INCREMENTO);
        let misturado = (((antigo >> 18) ^ antigo) >> 27) as u32;
        let rotacao = (antigo >> 59) as u32;
        misturado.rotate_right(rotacao)
    }

    /// Inteiro em 0..limite, por multiplicação e deslocamento.
    pub fn ate(&mut self, limite: u32) -> u32 {
        ((self.proximo() as u64 * limite as u64) >> 32) as u32
    }
}
