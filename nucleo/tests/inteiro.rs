//! Propriedades do inteiro grande, contra uma aritmética decimal ingênua
//! escrita aqui (dígito a dígito, sem nada em comum com a base 10⁹).

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::inteiro::Inteiro;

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

    /// Inteiro com partes que forçam vai-um, empréstimo e correção do quociente.
    fn inteiro(&mut self, partes: u64) -> (Inteiro, String) {
        let base = Inteiro::novo(1_000_000_000);
        let mut valor = Inteiro::novo(0);
        let mut texto = String::new();
        for _ in 0..self.ate(partes) + 1 {
            let parte = match self.ate(8) {
                0 => 0,
                1 => 1,
                2 => 999_999_999,
                3 => 999_999_998,
                4 => 500_000_000,
                5 => 499_999_999,
                _ => self.ate(1_000_000_000),
            };
            valor = valor.produto(&base).soma(&Inteiro::novo(parte));
            texto.push_str(&format!("{parte:09}"));
        }
        let texto = texto.trim_start_matches('0');
        (valor, if texto.is_empty() { "0" } else { texto }.to_owned())
    }
}

fn digitos(texto: &str) -> Vec<u32> {
    texto.bytes().rev().map(|b| u32::from(b - b'0')).collect()
}

fn texto(mut digitos: Vec<u32>) -> String {
    while digitos.len() > 1 && digitos.last() == Some(&0) {
        digitos.pop();
    }
    digitos.iter().rev().map(u32::to_string).collect()
}

fn soma_decimal(a: &str, b: &str) -> String {
    let (a, b) = (digitos(a), digitos(b));
    let mut saida = Vec::new();
    let mut vai = 0;
    for i in 0..=a.len().max(b.len()) {
        let t = a.get(i).unwrap_or(&0) + b.get(i).unwrap_or(&0) + vai;
        saida.push(t % 10);
        vai = t / 10;
    }
    texto(saida)
}

fn produto_decimal(a: &str, b: &str) -> String {
    let (a, b) = (digitos(a), digitos(b));
    let mut saida = vec![0; a.len() + b.len() + 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            saida[i + j] += x * y;
        }
    }
    let mut vai = 0;
    for d in &mut saida {
        let t = *d + vai;
        *d = t % 10;
        vai = t / 10;
    }
    texto(saida)
}

#[test]
fn soma_e_produto_iguais_aos_do_papel() {
    let mut s = Sorteio(0x9E37_79B9_7F4A_7C15);
    for _ in 0..1500 {
        let ((a, ta), (b, tb)) = (s.inteiro(12), s.inteiro(12));
        assert_eq!(a.to_string(), ta);
        assert_eq!(
            a.soma(&b).to_string(),
            soma_decimal(&ta, &tb),
            "{ta} + {tb}"
        );
        assert_eq!(
            a.produto(&b).to_string(),
            produto_decimal(&ta, &tb),
            "{ta} × {tb}"
        );
        assert_eq!(a.soma(&b), b.soma(&a));
        assert_eq!(a.produto(&b), b.produto(&a));
        assert_eq!(a.digitos(), ta.len());
    }
}

#[test]
fn divisao_exata_desfaz_o_produto() {
    let mut s = Sorteio(0xD1B5_4A32_D192_ED03);
    let (zero, um) = (Inteiro::novo(0), Inteiro::novo(1));
    for _ in 0..20_000 {
        let ((a, ta), (b, tb)) = (s.inteiro(9), s.inteiro(9));
        let p = a.produto(&b);
        if b == zero {
            assert_eq!(p.dividir_exato(&b), None);
            continue;
        }
        assert_eq!(p.dividir_exato(&b), Some(a.clone()), "{ta} × {tb} ÷ {tb}");
        if b != um {
            assert_eq!(
                p.soma(&um).dividir_exato(&b),
                None,
                "({ta} × {tb} + 1) ÷ {tb}"
            );
        }
    }
}

#[test]
fn potencia_igual_a_produto_repetido() {
    for base in [
        0,
        1,
        2,
        3,
        10,
        999,
        1000,
        999_999_999,
        1_000_000_000,
        u64::MAX,
    ] {
        let base = Inteiro::novo(base);
        let mut esperado = Inteiro::novo(1);
        for expoente in 0..70 {
            assert_eq!(base.potencia(expoente), esperado, "{base}^{expoente}");
            esperado = esperado.produto(&base);
        }
    }
}

/// Até 128 bits, a conversão `as f64` da linguagem é a mais próxima, com empate
/// para o par.
#[test]
fn para_f64_e_o_mais_proximo() {
    let mut s = Sorteio(0x94D0_49BB_1331_11EB);
    let dois_64 = Inteiro::novo(u64::MAX).soma(&Inteiro::novo(1));
    for i in 0..20_000 {
        // Metade dos casos fica no empate entre dois f64 ou a 1 dele.
        let v = if i % 2 == 0 {
            (u128::from(s.proximo()) << 64 | u128::from(s.proximo())) >> s.ate(128)
        } else {
            let meio = u128::from(s.proximo() >> 11 | 1 << 52) * 2 + 1;
            (meio << (s.ate(60) + 4)) + u128::from(s.ate(3)) - 1
        };
        let grande = Inteiro::novo((v >> 64) as u64)
            .produto(&dois_64)
            .soma(&Inteiro::novo(v as u64));
        assert_eq!(grande.to_string(), v.to_string());
        assert_eq!(grande.para_f64(), Some(v as f64), "{v}");
    }
}

#[test]
fn para_f64_no_limite() {
    let dois = Inteiro::novo(2);
    for k in 0..1024 {
        assert_eq!(
            dois.potencia(k).para_f64(),
            Some(2_f64.powi(k as i32)),
            "2^{k}"
        );
    }
    assert_eq!(dois.potencia(1024).para_f64(), None);
    // f64::MAX = (2^53 − 1)·2^971.
    let maior = Inteiro::novo((1 << 53) - 1).produto(&dois.potencia(971));
    assert_eq!(maior.para_f64(), Some(f64::MAX));
    assert_eq!(maior.soma(&Inteiro::novo(1)).para_f64(), None);
}

/// |mantissa·10^(e−casas) − valor| no máximo meia unidade da última casa.
#[test]
fn cientifica_arredonda_certo() {
    let mut s = Sorteio(0xBF58_476D_1CE4_E5B9);
    let conferir = |v: u128, casas: usize| {
        let grande = Inteiro::novo((v / 1_000_000_000_000_000_000) as u64)
            .produto(&Inteiro::novo(1_000_000_000_000_000_000))
            .soma(&Inteiro::novo((v % 1_000_000_000_000_000_000) as u64));
        let (mantissa, expoente) = grande.cientifica(casas);
        let digitos = mantissa.replace(',', "");
        assert_eq!(digitos.len(), casas + 1, "{v}: {mantissa}");
        assert_eq!(mantissa.contains(','), casas > 0, "{v}: {mantissa}");
        assert!(v == 0 || !mantissa.starts_with('0'), "{v}: {mantissa}");
        let m: u128 = digitos.parse().unwrap();
        if expoente >= casas {
            let unidade = 10_u128.pow((expoente - casas) as u32);
            assert!(
                (m * unidade).abs_diff(v) * 2 <= unidade,
                "{v}: {mantissa}e{expoente}"
            );
        } else {
            assert_eq!(m, v * 10_u128.pow((casas - expoente) as u32), "{v}");
        }
    };
    for casas in [0, 1, 6, 9] {
        for v in [
            0, 1, 9, 10, 94, 95, 99, 100, 9_999_994, 9_999_995, 99_999_999,
        ] {
            conferir(v, casas);
        }
        for i in 0..36 {
            conferir(10_u128.pow(i), casas);
            conferir(10_u128.pow(i + 1) - 1, casas);
        }
        for _ in 0..3000 {
            let v = (u128::from(s.proximo()) << 60 | u128::from(s.proximo())) >> s.ate(120);
            conferir(v % 10_u128.pow(36), casas);
        }
    }
}
