//! Funções especiais.

/// 1/√(2π).
const DENSIDADE_NO_ZERO: f64 = 0.398_942_280_401_432_7;

/// Até aqui vale a série; daqui em diante, a fração continuada. Em −1 a
/// subtração 0,5 − 0,34 ainda custa só uns 3 ulp, e a fração já converge.
const TROCA: f64 = 1.0;

/// Acumulada da normal padrão, Φ(x), com cada cauda calculada direto.
///
/// Φ(x) = erfc(−x/√2)/2 (DLMF 7.20.1). As fórmulas de erfc estão escritas já na
/// variável x: dividir por √2 antes arredondaria o argumento, e perto de
/// x = −38 isso custaria até x²·ε ≈ 3e-13.
///
/// ±∞ dão 1 e 0. NaN devolve NaN.
#[must_use]
pub fn phi(x: f64) -> f64 {
    if x.is_nan() {
        f64::NAN
    } else if x < -TROCA {
        cauda(-x)
    } else if x <= TROCA {
        0.5 + miolo(x)
    } else {
        1.0 - cauda(x)
    }
}

/// Cauda de cima da normal padrão, P(Z > x), calculada direto.
///
/// Use esta em vez de `1 − phi(x)`, que perde todos os dígitos para x grande.
#[must_use]
pub fn phi_superior(x: f64) -> f64 {
    phi(-x)
}

/// exp(−x²/2) como `(a, b)`, com valor a·b.
///
/// x² arredondado erraria o expoente em até x²·ε/2. Com h = x cortado em 1/256,
/// h² é exato e o resto (x−h)(x+h) é pequeno (rotina CALERF de
/// W. J. Cody, Netlib/SPECFUN). O produto fica aberto porque exp(−h²/2) sozinho já perderia dígitos em x = 38: quem chama
/// multiplica por `a` no fim e arredonda uma vez só.
fn exp_menos_meio_quadrado(x: f64) -> (f64, f64) {
    let h = (x * 256.0).trunc() / 256.0;
    let metade = (-h * h / 4.0).exp();
    let resto = (-(x - h) * (x + h) / 2.0).exp();
    (metade, metade * resto)
}

/// Φ(x) − 1/2 para |x| ≤ [`TROCA`], pela série DLMF 7.6.2:
/// φ(x)·(x + x³/3 + x⁵/(3·5) + ⋯). Os termos têm o mesmo sinal, sem cancelar.
fn miolo(x: f64) -> f64 {
    // Em |x| = 1 o primeiro termo que falta é 1/(3·5⋯41) < 1e-23.
    let soma = (1..=19)
        .rev()
        .fold(1.0, |s, k| 1.0 + s * x * x / f64::from(2 * k + 1));
    let (a, b) = exp_menos_meio_quadrado(x);
    x * soma * DENSIDADE_NO_ZERO * b * a
}

/// P(Z > x) para x > [`TROCA`], pela fração continuada DLMF 7.9.3 com z = ix/√2:
/// φ(x)/(x + 1/(x + 2/(x + 3/(x + ⋯)))).
fn cauda(x: f64) -> f64 {
    // Abaixo do menor subnormal; também evita ∞ − ∞ no quadrado partido.
    if x > 39.0 {
        return 0.0;
    }
    let (a, b) = exp_menos_meio_quadrado(x);
    DENSIDADE_NO_ZERO / denominador(x, niveis(x)) * b * a
}

/// Quantos níveis da fração bastam. Cortada no nível n, ela erra perto de
/// exp(−2x√n), então n cai com 1/x². A sobra constante cobre x grande.
/// Medido com 60 dígitos: o corte erra menos de 1e-17 em todo x > [`TROCA`].
fn niveis(x: f64) -> u32 {
    (300.0 / (x * x)) as u32 + 12
}

/// x + 1/(x + 2/(x + 3/(x + ⋯))), cortada no nível `n`.
///
/// De baixo para cima, com o número de níveis decidido antes: todos os termos são
/// positivos, então é estável, e não há laço que possa não convergir. O começo é
/// o ponto fixo t = x + n/t, bem mais perto do resto da fração do que t = x.
fn denominador(x: f64, n: u32) -> f64 {
    let inicio = f64::midpoint(x, (x * x + 4.0 * f64::from(n)).sqrt());
    (1..n).rev().fold(inicio, |t, k| x + f64::from(k) / t)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[track_caller]
    fn perto(obtido: f64, esperado: f64, tolerancia: f64) {
        let erro = (obtido / esperado - 1.0).abs();
        assert!(
            erro <= tolerancia,
            "obtido {obtido:e}, esperado {esperado:e}, erro {erro:e}"
        );
    }

    /// Esperados calculados à parte com 60 dígitos (série e fração em decimal).
    #[test]
    fn valores_conhecidos() {
        for (x, esperado) in [
            (-37.0, 5.725_571_222_524_577e-300),
            (-20.0, 2.753_624_118_606_233_7e-89),
            (-8.0, 6.220_960_574_271_784e-16),
            (-3.0, 0.001_349_898_031_630_094_6),
            (-1.96, 0.024_997_895_148_220_435),
            (-1.0, 0.158_655_253_931_457_05),
            (-0.5, 0.308_537_538_725_986_9),
            (0.5, 0.691_462_461_274_013_1),
            (1.0, 0.841_344_746_068_542_9),
            (1.96, 0.975_002_104_851_779_5),
            (3.0, 0.998_650_101_968_369_9),
            (8.0, 0.999_999_999_999_999_3),
        ] {
            perto(phi(x), esperado, 2e-15);
        }
        assert_eq!(phi(0.0), 0.5);
        assert_eq!(phi(-0.0), 0.5);
    }

    /// Aqui o f64 é subnormal: vale o espaçamento, não o erro relativo.
    #[test]
    fn cauda_subnormal() {
        let erro = (phi(-38.0) - 2.885_428_35e-316).abs();
        assert!(erro <= f64::from_bits(1), "{erro:e}");
        assert_eq!(phi(-39.0), 0.0);
    }

    #[test]
    fn extremos() {
        assert_eq!(phi(f64::INFINITY), 1.0);
        assert_eq!(phi(f64::NEG_INFINITY), 0.0);
        assert_eq!(phi_superior(f64::INFINITY), 0.0);
        assert_eq!(phi_superior(f64::NEG_INFINITY), 1.0);
        assert_eq!(phi(f64::MAX), 1.0);
        assert_eq!(phi(f64::MIN), 0.0);
        assert!(phi(f64::NAN).is_nan());
        assert!(phi_superior(f64::NAN).is_nan());
    }

    /// Série e fração são contas independentes; na troca têm de coincidir.
    #[test]
    fn metodos_concordam_na_troca() {
        for i in -100..=100 {
            let x = TROCA + f64::from(i) / 1000.0;
            perto(cauda(x), 0.5 - miolo(x), 2e-15);
        }
    }

    #[test]
    fn niveis_bastam() {
        for i in 0..=3800 {
            let x = 1.0 + f64::from(i) / 100.0;
            let n = niveis(x);
            perto(denominador(x, n), denominador(x, 4 * n), 5e-16);
        }
    }

    #[test]
    fn cresce_e_as_caudas_somam_um() {
        let mut antes = 0.0;
        for i in -4000..=4000 {
            let x = f64::from(i) / 100.0;
            assert!(phi(x) >= antes, "Φ caiu em {x}");
            antes = phi(x);
            assert!((phi(x) + phi_superior(x) - 1.0).abs() <= 2.0 * f64::EPSILON);
        }
    }
}
