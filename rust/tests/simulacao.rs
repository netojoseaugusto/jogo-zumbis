use jogo_zumbis::aleatorio::Pcg32;
use jogo_zumbis::desenho::{ALTURA, LARGURA, desenhar};
use jogo_zumbis::grade::Grade;
use jogo_zumbis::simulacao::*;
use jogo_zumbis::visual::{Arte, Visual};

const ENTRADAS: &[u8] = include_bytes!("../../web/entradas.bin");

fn executar(semente: u32, modo: Modo, quantidade: u32, passos: usize) -> Jogo {
    let mut jogo = Jogo::novo(semente, modo, quantidade);
    for &entrada in &ENTRADAS[..passos] {
        jogo.atualizar(entrada as u32);
    }
    jogo
}

fn hash_da_tela(jogo: &Jogo) -> u32 {
    let mut buffer = vec![0u32; LARGURA * ALTURA];
    desenhar(jogo, &mut buffer);
    hash_do_buffer(&buffer)
}

fn hash_do_buffer(buffer: &[u32]) -> u32 {
    buffer.iter().flat_map(|p| p.to_le_bytes()).fold(2166136261u32, |h, b| {
        (h ^ b as u32).wrapping_mul(16777619)
    })
}

#[test]
fn pcg32_confere_com_a_referencia_oficial() {
    let mut g = Pcg32::novo(42);
    let obtidos: Vec<u32> = (0..6).map(|_| g.proximo()).collect();
    assert_eq!(
        obtidos,
        [0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e]
    );
}

#[test]
fn mesma_semente_e_entradas_dao_o_mesmo_hash() {
    for (modo, quantidade) in [(Modo::Jogo, 0), (Modo::Teste, 1000)] {
        let mut a = Jogo::novo(42, modo, quantidade);
        let mut b = Jogo::novo(42, modo, quantidade);
        for &entrada in ENTRADAS {
            a.atualizar(entrada as u32);
            b.atualizar(entrada as u32);
            assert_eq!(a.hash(), b.hash(), "divergiu no passo {}", a.passos);
        }
    }
}

#[test]
fn semente_e_entradas_influenciam_o_hash() {
    let base = executar(42, Modo::Teste, 100, 600).hash();
    assert_ne!(base, executar(43, Modo::Teste, 100, 600).hash());
    let mut parado = Jogo::novo(42, Modo::Teste, 100);
    for _ in 0..600 {
        parado.atualizar(0);
    }
    assert_ne!(base, parado.hash());
}

/// Cenário pequeno e denso, com coordenadas negativas, posições repetidas,
/// empates e grupos separados por exatamente uma volta da grade (4096 px).
fn cenario(g: &mut Pcg32) -> Vec<Zumbi> {
    let quantidade = 1 + g.ate(80);
    (0..quantidade)
        .map(|_| {
            let volta = [0.0, 0.0, 0.0, 4096.0, -4096.0][g.ate(5) as usize];
            let fracao = [0.0, 0.5, 0.3][g.ate(3) as usize];
            Zumbi {
                x: g.ate(120) as f32 - 60.0 + volta + fracao,
                y: g.ate(120) as f32 - 60.0,
                morto: g.ate(10) == 0,
            }
        })
        .collect()
}

fn mais_proximo_forca_bruta(zumbis: &[Zumbi], x: f32, y: f32, raio: f32) -> Option<usize> {
    let mut melhor = None;
    let mut melhor_d2 = raio * raio;
    for (i, z) in zumbis.iter().enumerate() {
        let (dx, dy) = (z.x - x, z.y - y);
        let d2 = dx * dx + dy * dy;
        if !z.morto && d2 < melhor_d2 {
            melhor = Some(i);
            melhor_d2 = d2;
        }
    }
    melhor
}

#[test]
fn grade_acha_o_mesmo_alvo_que_a_forca_bruta() {
    let mut g = Pcg32::novo(7);
    let mut grade = Grade::nova();
    let mut achados = 0;
    for _ in 0..3000 {
        let zumbis = cenario(&mut g);
        grade.montar(&zumbis);
        let x = g.ate(160) as f32 - 80.0;
        let y = g.ate(160) as f32 - 80.0;
        for raio in [DISTANCIA_ACERTO, DISTANCIA_CONTATO, 60.0, ALCANCE_ARMA] {
            let esperado = mais_proximo_forca_bruta(&zumbis, x, y, raio);
            assert_eq!(grade.mais_proximo(&zumbis, x, y, raio), esperado);
            achados += esperado.is_some() as u32;
        }
    }
    assert!(achados > 3000, "cenários vazios demais: {achados}");
}

#[test]
fn grade_acha_as_mesmas_colisoes_que_a_forca_bruta() {
    let mut g = Pcg32::novo(11);
    let mut grade = Grade::nova();
    let mut total = 0;
    for _ in 0..3000 {
        let zumbis = cenario(&mut g);
        grade.montar(&zumbis);
        let sobrepostos = |i: usize, j: usize| {
            let (dx, dy) = (zumbis[i].x - zumbis[j].x, zumbis[i].y - zumbis[j].y);
            i != j && dx * dx + dy * dy < DIAMETRO_ZUMBI * DIAMETRO_ZUMBI
        };
        for i in 0..zumbis.len() {
            let esperado: Vec<usize> = (0..zumbis.len()).filter(|&j| sobrepostos(i, j)).collect();
            let (cx, cy) = (
                jogo_zumbis::grade::celula(zumbis[i].x),
                jogo_zumbis::grade::celula(zumbis[i].y),
            );
            let mut obtido = Vec::new();
            for gy in cy - 1..=cy + 1 {
                for gx in cx - 1..=cx + 1 {
                    let itens = grade.itens_da_celula(gx, gy);
                    obtido.extend(itens.iter().map(|&j| j as usize).filter(|&j| sobrepostos(i, j)));
                }
            }
            obtido.sort();
            assert_eq!(obtido, esperado);
            // Sem vizinho sobreposto não pode haver empurrão.
            if esperado.is_empty() {
                let v = examinar_vizinhos(&grade, &zumbis, i, 1.0, 0.0);
                assert_eq!((v.ex, v.ey, v.bloqueado), (0.0, 0.0, false));
            }
            total += esperado.len();
        }
    }
    assert!(total > 3000, "cenários sem colisões: {total}");
}

#[test]
fn zumbis_na_mesma_posicao_se_separam() {
    let mut jogo = Jogo::novo(1, Modo::Teste, 2);
    jogo.zumbis[0] = Zumbi { x: 1000.0, y: 0.0, morto: false };
    jogo.zumbis[1] = jogo.zumbis[0];
    for _ in 0..60 {
        jogo.atualizar(0);
    }
    let dx = jogo.zumbis[0].x - jogo.zumbis[1].x;
    let dy = jogo.zumbis[0].y - jogo.zumbis[1].y;
    assert!((dx * dx + dy * dy).sqrt() > 12.0);
}

#[test]
fn dez_mil_zumbis_continuam_validos_apos_3600_passos() {
    let jogo = executar(42, Modo::Teste, 10_000, 3600);
    assert_eq!(jogo.passos, 3600);
    assert_eq!(jogo.zumbis.len(), 10_000);
    assert_eq!(jogo.vida, VIDA_INICIAL);
    assert!(jogo.x.is_finite() && jogo.y.is_finite());
    // Ninguém nasce além do raio máximo e todos andam para o jogador. A folga
    // cobre o caminho que o jogador percorre antes de os mais distantes chegarem.
    let limite = (RAIO_MIN_TESTE + 1414 + 1000) as f32;
    for z in &jogo.zumbis {
        assert!(z.x.is_finite() && z.y.is_finite());
        assert!((z.x - jogo.x).abs() < limite && (z.y - jogo.y).abs() < limite);
        assert!(!z.morto);
    }
    // A multidão não se comprime: no máximo alguns zumbis por célula de 16 px.
    let mut grade = Grade::nova();
    grade.montar(&jogo.zumbis);
    for c in 0..256 * 256 {
        assert!(grade.itens_da_celula(c % 256, c / 256).len() <= 8);
    }
}

#[test]
fn jogador_parado_perde_e_o_estado_congela() {
    let mut jogo = Jogo::novo(42, Modo::Jogo, 0);
    while !jogo.fim {
        jogo.atualizar(0);
        assert!(jogo.passos < 60 * 60 * 10, "o jogo não termina");
    }
    assert_eq!(jogo.vida, 0);
    let hash = jogo.hash();
    jogo.atualizar(DIREITA);
    assert_eq!(jogo.hash(), hash);
}

/// Confere as linhas de vetores.txt com a quantidade pedida. Se um port chega
/// aos mesmos números, ele simula exatamente o mesmo jogo.
fn conferir_vetores(modo: Modo, quantidade: u32) {
    let mut jogo = Jogo::novo(42, modo, quantidade);
    let mut conferidos = 0;
    for linha in include_str!("../../vetores/vetores.txt").lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = linha.split_whitespace().collect();
        if c[0] != (modo as u32).to_string() || c[1] != quantidade.to_string() {
            continue;
        }
        let passos: u32 = c[2].parse().unwrap();
        while jogo.passos < passos {
            jogo.atualizar(ENTRADAS[jogo.passos as usize] as u32);
        }
        let obtido = format!("{:08x} {:08x} {}", jogo.hash(), hash_da_tela(&jogo), jogo.pontos);
        assert_eq!(obtido, c[3..].join(" "), "modo {modo:?}, {quantidade} zumbis, passo {passos}");
        conferidos += 1;
    }
    assert!(conferidos > 0);
}

#[test]
fn vetores_do_jogo() {
    conferir_vetores(Modo::Jogo, 0);
}

#[test]
fn vetores_com_1000_zumbis() {
    conferir_vetores(Modo::Teste, 1000);
}

#[test]
fn vetores_com_10000_zumbis() {
    conferir_vetores(Modo::Teste, 10_000);
}

#[test]
fn vetores_com_50000_zumbis() {
    conferir_vetores(Modo::Teste, 50_000);
}

/// O visual sombrio também é reproduzível, e usá-lo não altera a simulação.
fn conferir_visual(modo: Modo, quantidade: u32) {
    let arte = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/arte.bin")).unwrap();
    let mut visual = Visual::novo(Arte::ler(&arte).expect("arte.bin inválido"));
    let mut buffer = vec![0u32; LARGURA * ALTURA];
    let mut jogo = Jogo::novo(42, modo, quantidade);
    let mut conferidos = 0;
    for linha in include_str!("../../vetores/vetores_visual.txt").lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = linha.split_whitespace().collect();
        if c[0] != (modo as u32).to_string() || c[1] != quantidade.to_string() {
            continue;
        }
        while jogo.passos < c[2].parse().unwrap() {
            jogo.atualizar(ENTRADAS[jogo.passos as usize] as u32);
            visual.animar(&jogo);
        }
        visual.desenhar(&jogo, &mut buffer);
        assert_eq!(format!("{:08x}", hash_do_buffer(&buffer)), c[3], "{linha}");
        conferidos += 1;
    }
    assert!(conferidos > 0);
    assert_eq!(jogo.hash(), executar(42, modo, quantidade, jogo.passos as usize).hash());
}

#[test]
fn visual_do_jogo() {
    conferir_visual(Modo::Jogo, 0);
}

#[test]
fn visual_com_1000_zumbis() {
    conferir_visual(Modo::Teste, 1000);
}

#[test]
fn visual_com_10000_zumbis() {
    conferir_visual(Modo::Teste, 10_000);
}

#[test]
fn arte_invalida_e_recusada() {
    assert!(Arte::ler(b"").is_none());
    assert!(Arte::ler(b"ARTE").is_none());
    let arte = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/arte.bin")).unwrap();
    assert!(Arte::ler(&arte[..arte.len() - 1]).is_none());
}

/// Depois do fim de jogo a simulação para, mas a animação de queda continua.
#[test]
fn visual_continua_apos_o_fim_de_jogo() {
    let arte = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/arte.bin")).unwrap();
    let mut visual = Visual::novo(Arte::ler(&arte).unwrap());
    let mut buffer = vec![0u32; LARGURA * ALTURA];
    let mut jogo = Jogo::novo(42, Modo::Jogo, 0);
    let mut depois = 0;
    while depois < 1000 {
        jogo.atualizar(0);
        visual.animar(&jogo);
        depois += jogo.fim as u32;
    }
    visual.desenhar(&jogo, &mut buffer);
}
