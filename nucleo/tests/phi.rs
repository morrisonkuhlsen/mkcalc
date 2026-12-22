//! Propriedades da normal padrão acumulada.

use nucleo::especiais::{phi, phi_superior};

fn sortear(estado: &mut u64) -> f64 {
    *estado ^= *estado << 13;
    *estado ^= *estado >> 7;
    *estado ^= *estado << 17;
    (*estado >> 11) as f64 / (1_u64 << 53) as f64
}

fn perto(obtido: f64, esperado: f64, relativo: f64) -> bool {
    (obtido - esperado).abs() <= relativo * esperado.abs()
}

/// Passo de 2⁻¹⁰: a variação da função passa muito do arredondamento.
#[test]
fn nao_decresce() {
    let mut anterior = 0.0;
    for i in -41_000..=41_000 {
        let x = f64::from(i) / 1024.0;
        let valor = phi(x);
        assert!((0.0..=1.0).contains(&valor), "phi({x}) = {valor:e}");
        assert!(valor >= anterior, "phi({x}) = {valor:e} < {anterior:e}");
        if x > -38.0 && x < 7.0 {
            assert!(valor > anterior, "phi parada em {x}");
        }
        anterior = valor;
    }
}

/// Entre f64 vizinhos só o arredondamento pode aparecer, inclusive em ±1,
/// onde a série dá lugar à fração continuada.
#[test]
fn sem_degrau_entre_vizinhos() {
    let mut estado = 0x2545_F491_4F6C_DD1D;
    let mut pontos = vec![-1.0, 1.0, 0.0, 39.0, -39.0];
    pontos.extend((0..20_000).map(|_| sortear(&mut estado) * 45.0 - 37.0));
    for x in pontos {
        let (a, b) = (phi(x), phi(f64::next_up(x)));
        // Um ulp de x muda a cauda em x·ulp(x) ≤ x²·ε.
        let folga = (8.0 + 2.0 * x * x) * f64::EPSILON;
        assert!(perto(b, a, folga), "x = {x}: {a:e} e {b:e}");
    }
}

#[test]
fn as_duas_caudas_somam_um() {
    let mut estado = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..50_000 {
        let x = (sortear(&mut estado) - 0.5) * 80.0;
        assert!((phi(x) + phi(-x) - 1.0).abs() <= f64::EPSILON, "x = {x}");
        assert_eq!(phi_superior(x).to_bits(), phi(-x).to_bits(), "x = {x}");
        // A complementar não pode ser 1 − cdf: cada cauda pequena é positiva.
        if x > 0.0 && x < 38.0 {
            assert!(phi_superior(x) > 0.0, "x = {x}");
        }
    }
}

/// Φ(b) − Φ(a) contra a integral da densidade, por Simpson. O trecho fica do
/// lado esquerdo, onde a diferença não perde algarismos.
#[test]
fn diferenca_e_a_integral_da_densidade() {
    let densidade = |x: f64| (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
    let mut a = -30.0;
    while a < 1.5 {
        let largura = 0.5;
        let n = 400;
        let h = largura / f64::from(n);
        let mut soma = densidade(a) + densidade(a + largura);
        for i in 1..n {
            let peso = if i % 2 == 1 { 4.0 } else { 2.0 };
            soma += peso * densidade(a + f64::from(i) * h);
        }
        let integral = soma * h / 3.0;
        // Simpson erra h⁴·|f⁗|/180, com |f⁗| da ordem de a⁴·f.
        let folga = 1e-13 + (h * a.abs().max(2.0)).powi(4);
        let diferenca = phi(a + largura) - phi(a);
        assert!(
            perto(diferenca, integral, folga),
            "de {a}: {diferenca:e} e {integral:e}"
        );
        a += 0.25;
    }
}

/// x/(x²+1) < P(Z > x)/φ(x) < 1/x, as cotas de Mills (DLMF 7.8.2 dá a mesma ordem).
#[test]
fn cauda_dentro_das_cotas_de_mills() {
    for i in 10..370 {
        let x = f64::from(i) / 10.0;
        let densidade = (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
        let razao = phi_superior(x) / densidade;
        let folga = 1.0 + (x * x + 8.0) * f64::EPSILON;
        assert!(razao * folga > x / (x * x + 1.0), "x = {x}");
        assert!(razao < folga / x, "x = {x}");
    }
}

#[test]
fn valores_especiais() {
    assert_eq!(phi(0.0), 0.5);
    assert_eq!(phi(-0.0), 0.5);
    for (x, esperado) in [
        (f64::INFINITY, 1.0),
        (f64::NEG_INFINITY, 0.0),
        (f64::MAX, 1.0),
        (f64::MIN, 0.0),
        (5e-324, 0.5),
        (-5e-324, 0.5),
        (1e300, 1.0),
        (-1e300, 0.0),
        (-40.0, 0.0),
    ] {
        assert_eq!(phi(x), esperado, "phi({x:e})");
    }
    assert!(phi(f64::NAN).is_nan());
    // Perto de zero, Φ(x) − 1/2 = x/√(2π).
    assert!(perto(phi(1e-6) - 0.5, 3.989_422_804e-7, 1e-9));
}
