//! Grade espacial sobre um mapa sem limites.
//!
//! São 256x256 células de 16 px. A coordenada da célula dá a volta (`& 255`),
//! então zumbis distantes podem cair na mesma célula. Isso não altera nenhum
//! resultado, porque quem consulta sempre confere a distância real.

use crate::simulacao::Zumbi;

pub const TAMANHO_CELULA: f32 = 16.0;
pub const LADO: usize = 256;
const MASCARA: i32 = LADO as i32 - 1;

pub struct Grade {
    /// A célula `c` ocupa `itens[inicio[c]..inicio[c + 1]]`.
    inicio: Vec<u32>,
    /// Índices de zumbis, agrupados por célula e crescentes dentro de cada uma.
    itens: Vec<u32>,
}

/// Coordenada de célula (sem dar a volta) de uma posição.
pub fn celula(v: f32) -> i32 {
    (v / TAMANHO_CELULA).floor() as i32
}

fn indice(cx: i32, cy: i32) -> usize {
    ((cy & MASCARA) as usize) * LADO + (cx & MASCARA) as usize
}

impl Grade {
    pub fn nova() -> Grade {
        Grade { inicio: vec![0; LADO * LADO + 1], itens: Vec::new() }
    }

    /// Ordenação por contagem: conta, acumula e distribui.
    pub fn montar(&mut self, zumbis: &[Zumbi]) {
        self.inicio.fill(0);
        self.itens.resize(zumbis.len(), 0);
        for z in zumbis {
            self.inicio[indice(celula(z.x), celula(z.y))] += 1;
        }
        // Cada posição passa a guardar o FIM da sua célula.
        let mut soma = 0;
        for v in self.inicio.iter_mut() {
            soma += *v;
            *v = soma;
        }
        // De trás para frente, cada fim recua até virar o início da célula.
        for i in (0..zumbis.len()).rev() {
            let c = indice(celula(zumbis[i].x), celula(zumbis[i].y));
            self.inicio[c] -= 1;
            self.itens[self.inicio[c] as usize] = i as u32;
        }
    }

    /// Índices dos zumbis guardados na célula.
    pub fn itens_da_celula(&self, cx: i32, cy: i32) -> &[u32] {
        let c = indice(cx, cy);
        &self.itens[self.inicio[c] as usize..self.inicio[c + 1] as usize]
    }

    /// Zumbi vivo mais próximo com distância menor que `raio`.
    /// Em caso de empate vence o menor índice.
    pub fn mais_proximo(&self, zumbis: &[Zumbi], x: f32, y: f32, raio: f32) -> Option<usize> {
        let mut melhor = None;
        let mut melhor_d2 = raio * raio;
        for cy in celula(y - raio)..=celula(y + raio) {
            for cx in celula(x - raio)..=celula(x + raio) {
                for &j in self.itens_da_celula(cx, cy) {
                    let j = j as usize;
                    let z = &zumbis[j];
                    if z.morto {
                        continue;
                    }
                    let dx = z.x - x;
                    let dy = z.y - y;
                    let d2 = dx * dx + dy * dy;
                    let empate = d2 == melhor_d2 && melhor.is_some_and(|m| j < m);
                    if d2 < melhor_d2 || empate {
                        melhor = Some(j);
                        melhor_d2 = d2;
                    }
                }
            }
        }
        melhor
    }
}
