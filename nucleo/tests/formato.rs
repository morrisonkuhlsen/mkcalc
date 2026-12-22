//! Ida e volta dos números em texto.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::expressao::resolver;
use nucleo::formato::{fracao, ler_numero, milhar, numero, para_campo};
use nucleo::modo::TipoCampo;

struct Sorteio(u64);

impl Sorteio {
    /// xorshift64 (Marsaglia, 2003).
    fn proximo(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn ate(&mut self, limite: u64) -> u64 {
        (self.proximo() >> 11) % limite
    }
}

/// Extremos, vizinhos das trocas de formato e f64 com bits quaisquer.
fn valores(quantos: usize) -> Vec<f64> {
    let mut saida = vec![
        0.0,
        -0.0,
        0.1,
        0.1 + 0.2,
        1.0 / 3.0,
        1e23,
        9e15,
        123_456.789,
    ];
    for v in [
        f64::MAX,
        f64::MIN_POSITIVE,
        5e-324,
        2.225_073_858_507_201e-308,
        1e-5,
        1e15,
        1e10,
        1e16,
        9_007_199_254_740_992.0,
        1.0,
        10.0,
        1000.0,
    ] {
        saida.extend([v, f64::next_down(v)]);
        if v < f64::MAX {
            saida.push(f64::next_up(v));
        }
    }
    let mut s = Sorteio(0x2545_F491_4F6C_DD1D);
    while saida.len() < quantos {
        let bits = s.proximo();
        let v = f64::from_bits(match bits % 4 {
            // Subnormal.
            0 => bits >> 12,
            // Expoente perto do zero, onde o formato muda.
            1 => (bits >> 12) | ((983 + s.ate(110)) << 52),
            _ => bits,
        });
        if v.is_finite() {
            saida.push(v);
        }
    }
    let negativos: Vec<f64> = saida.iter().map(|v| -v).collect();
    saida.extend(negativos);
    saida
}

#[test]
fn campo_numerico_volta_ao_mesmo_valor() {
    for v in valores(20_000) {
        let texto = para_campo(v, TipoCampo::Numero);
        assert_eq!(ler_numero("x", &texto).unwrap(), v, "{v:e} → {texto}");
        assert!(!texto.contains(['.', '-', 'E']), "{texto}");
    }
}

#[test]
fn campo_de_texto_volta_ao_mesmo_valor() {
    for v in valores(4_000) {
        let texto = para_campo(v, TipoCampo::Texto);
        let obtido = |t: &str| resolver(t, None).map(|c| c.valor);
        assert_eq!(obtido(&texto), Ok(v), "{v:e} → {texto}");
        assert_eq!(obtido(&format!("−{texto}")), Ok(-v), "{v:e} → −{texto}");
        assert_eq!(obtido(&format!("1×{texto}")), Ok(v), "{v:e} → 1×{texto}");
        assert_eq!(obtido(&format!("{texto}÷1")), Ok(v), "{v:e} → {texto}÷1");
        assert_eq!(obtido(&format!("{texto}^1")), Ok(v), "{v:e} → {texto}^1");
    }
}

#[test]
fn campo_sem_valor_finito_fica_vazio() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for tipo in [TipoCampo::Numero, TipoCampo::Texto] {
            assert_eq!(para_campo(v, tipo), "");
        }
    }
}

/// O texto do visor, relido, está a no máximo meia unidade do último algarismo.
#[test]
fn visor_arredonda_certo() {
    for v in valores(4_000) {
        for algarismos in [1, 4, 10, 15, 17] {
            let texto = numero(v, algarismos);
            assert!(!texto.contains(['.', '-']), "{texto}");
            assert_eq!(texto.starts_with('−'), v < 0.0, "{v:e} → {texto}");
            assert_eq!(texto == "0", v == 0.0, "{v:e} → {texto}");
            let sem_expoente = texto.split('e').next().unwrap();
            let digitos: String = sem_expoente.chars().filter(char::is_ascii_digit).collect();
            let significativos = digitos.trim_start_matches('0');
            assert!(
                sem_expoente.contains(',') || significativos.len() <= algarismos.max(6),
                "{v:e} com {algarismos} → {texto}"
            );
            // Relê sem passar por f64::MAX: 1,8e308 não cabe.
            let relido: f64 = texto.replace(',', ".").replace('−', "-").parse().unwrap();
            if v == 0.0 || !relido.is_finite() || v.abs() < 1e-300 {
                continue;
            }
            let folga = 0.5 * 10_f64.powi(1 - algarismos as i32) + 4.0 * f64::EPSILON;
            assert!(
                (relido - v).abs() <= folga * v.abs() * (1.0 + 1e-9),
                "{v:e} com {algarismos} → {texto}"
            );
        }
    }
}

#[test]
fn milhar_so_acrescenta_pontos() {
    let mut texto = String::new();
    for n in 1..400 {
        texto.push(char::from(b'0' + (n * 7 % 10) as u8));
        let com_pontos = milhar(&texto);
        assert_eq!(com_pontos.replace('.', ""), texto);
        let grupos: Vec<&str> = com_pontos.split('.').collect();
        assert!((1..=3).contains(&grupos[0].len()));
        assert!(grupos[1..].iter().all(|g| g.len() == 3), "{com_pontos}");
    }
}

#[test]
fn texto_estranho_no_campo() {
    for vazio in ["", " ", "\t", " \n ", "\u{a0}\u{2003}"] {
        let e = ler_numero("k", vazio).unwrap_err().0;
        assert!(
            e.contains("Preencha") && e.contains("“k”"),
            "{vazio:?}: {e}"
        );
    }
    for errado in [
        ",", "+", "−", "--1", "−−1", "+−1", "1−", "1,2,3", "1,,2", "1 2", "1\t2", "1\n2", "e",
        "e5", "5e", "5e−", "5e1,5", "1.000", "1.5", "NaN", "nan", "inf", "−inf", "infinity",
        "0x10", "1_000", "٣", "²", "½", "1;2", "２", "1\u{0}", "∞", "1E5", "π", "1/2", "1%",
    ] {
        let e = ler_numero("k", errado).unwrap_err().0;
        assert!(e.contains("“k”"), "{errado:?}: {e}");
    }
    for (texto, esperado) in [
        ("5,", 5.0),
        (",5", 0.5),
        ("+5", 5.0),
        ("\t−2,5\r\n", -2.5),
        ("−0", 0.0),
        ("007", 7.0),
        ("1e3", 1000.0),
    ] {
        let v = ler_numero("k", texto).unwrap();
        assert_eq!(v, esperado, "{texto:?}");
        assert!(v != 0.0 || v.is_sign_positive(), "{texto:?} deu −0");
    }
    assert!(ler_numero("k", &"9".repeat(5000)).is_err());
    assert!(ler_numero("k", "1e999").is_err());
    assert_eq!(
        ler_numero("k", &format!("0,{}", "3".repeat(5000))),
        Ok(1.0 / 3.0)
    );
}

fn mdc(a: u128, b: u128) -> u128 {
    if b == 0 { a } else { mdc(b, a % b) }
}

fn partes(fracao: &str) -> (u128, u128) {
    let (h, k) = fracao.trim_start_matches('−').split_once('/').unwrap();
    (h.parse().unwrap(), k.parse().unwrap())
}

/// Toda fração p/q com q até 300 é reconhecida e sai irredutível.
#[test]
fn fracao_simples_e_reconhecida() {
    for q in 2..=300_u32 {
        for p in (1..3 * q).step_by(1 + q as usize / 40) {
            let d = mdc(p.into(), q.into()) as u32;
            let esperado = (q != d).then(|| format!("{}/{}", p / d, q / d));
            let v = f64::from(p) / f64::from(q);
            assert_eq!(fracao(v), esperado, "{p}/{q}");
            assert_eq!(fracao(-v), esperado.map(|t| format!("−{t}")), "−{p}/{q}");
        }
    }
}

/// Um decimal digitado com até 10 algarismos ou não ganha fração, ou ganha a
/// exata: h/k = m/10^d.
#[test]
fn fracao_de_decimal_digitado_e_exata() {
    let mut s = Sorteio(0x9E37_79B9_7F4A_7C15);
    let mut falhas = Vec::new();
    for _ in 0..150_000 {
        let casas = 1 + s.ate(9) as u32;
        let algarismos = 1 + s.ate(10) as u32;
        let m = 1 + s.ate(10_u64.pow(algarismos));
        let potencia = 10_u64.pow(casas);
        let v = m as f64 / potencia as f64;
        if let Some(f) = fracao(v) {
            let (h, k) = partes(&f);
            if h * u128::from(potencia) != u128::from(m) * k {
                falhas.push((algarismos, format!("{v} → {f}")));
            }
        }
    }
    falhas.sort();
    let exemplos: Vec<_> = falhas.iter().take(8).map(|(_, f)| f.as_str()).collect();
    assert!(
        falhas.is_empty(),
        "{} de 150000 decimais com fração errada:\n{}",
        falhas.len(),
        exemplos.join("\n")
    );
}

#[test]
fn fracao_so_quando_ha_uma() {
    for v in [
        0.0,
        -0.0,
        1.0,
        -7.0,
        1e300,
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
    ] {
        assert_eq!(fracao(v), None, "{v}");
    }
    for v in valores(20_000) {
        if let Some(f) = fracao(v) {
            let (h, k) = partes(&f);
            assert!(k > 1 && mdc(h, k) == 1, "{v:e} → {f}");
            assert!((h as f64 / k as f64 - v.abs()).abs() <= 1e-13 * v.abs().max(1.0));
        }
    }
}
