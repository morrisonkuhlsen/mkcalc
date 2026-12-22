//! Números em texto e texto em números, no formato do idioma.

use crate::idioma::{frase, marca_decimal};
use crate::modo::{Erro, TipoCampo};

/// Algarismos significativos no visor.
pub const ALGARISMOS_VISOR: usize = 10;

/// Número com até `algarismos` significativos, sem zeros à direita.
///
/// Passa para a forma `1,2345e−8` quando a parte inteira não cabe nos
/// algarismos pedidos ou quando o valor é menor que 0,00001. Nenhum valor
/// diferente de zero aparece como zero.
#[must_use]
pub fn numero(valor: f64, algarismos: usize) -> String {
    if !valor.is_finite() {
        return frase("indefinido", "undefined").to_owned();
    }
    if valor == 0.0 {
        return "0".to_owned();
    }
    let algarismos = algarismos.clamp(1, 17);
    Decimal::de_f64(valor, algarismos).escrever(algarismos)
}

/// Número em decimal, já arredondado: ±d,ddd × 10^`expoente`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Decimal {
    pub negativo: bool,
    /// Sem zeros nas pontas. O zero é a sequência vazia.
    pub digitos: String,
    /// Expoente do primeiro dígito.
    pub expoente: i32,
}

impl Decimal {
    /// `digitos` pode ter zeros nas pontas; `expoente` é o do primeiro deles.
    pub fn novo(negativo: bool, digitos: &str, expoente: i32) -> Self {
        let sem_zeros = digitos.trim_start_matches('0');
        let zeros = (digitos.len() - sem_zeros.len()) as i32;
        Self {
            negativo: negativo && !sem_zeros.is_empty(),
            digitos: sem_zeros.trim_end_matches('0').to_owned(),
            expoente: if sem_zeros.is_empty() {
                0
            } else {
                expoente - zeros
            },
        }
    }

    pub fn de_f64(valor: f64, algarismos: usize) -> Self {
        // O expoente é lido depois do arredondamento: 9,9999999999 já virou 10.
        let texto = format!("{:.*e}", algarismos.max(1) - 1, valor.abs());
        let (mantissa, expoente) = texto.split_once('e').unwrap_or((&texto, "0"));
        let digitos: String = mantissa.chars().filter(char::is_ascii_digit).collect();
        Self::novo(valor < 0.0, &digitos, expoente.parse().unwrap_or(0))
    }

    /// Com no máximo `algarismos`, o meio para longe do zero.
    pub fn arredondado(&self, algarismos: usize) -> Self {
        let Some(&seguinte) = self.digitos.as_bytes().get(algarismos) else {
            return self.clone();
        };
        let ficam = &self.digitos[..algarismos];
        if seguinte < b'5' {
            return Self::novo(self.negativo, ficam, self.expoente);
        }
        // Os noves do fim viram zeros, e o dígito antes deles sobe.
        let ficam = ficam.trim_end_matches('9');
        match ficam.as_bytes().last() {
            Some(&ultimo) => {
                let mut digitos = ficam[..ficam.len() - 1].to_owned();
                digitos.push(char::from(ultimo + 1));
                Self::novo(self.negativo, &digitos, self.expoente)
            }
            None => Self::novo(self.negativo, "1", self.expoente + 1),
        }
    }

    /// O `f64` mais próximo.
    pub fn valor(&self) -> f64 {
        let sinal = if self.negativo { "-" } else { "" };
        let ultimo = self.expoente - self.digitos.len() as i32 + 1;
        format!("{sinal}0{}e{ultimo}", self.digitos)
            .parse()
            .unwrap_or(f64::NAN)
    }

    /// Texto do visor. Passa para `1,2e−8` como [`numero`] descreve.
    pub fn escrever(&self, algarismos: usize) -> String {
        let (digitos, expoente) = (self.digitos.as_str(), self.expoente);
        if digitos.is_empty() {
            return "0".to_owned();
        }
        let sinal = if self.negativo { "−" } else { "" };
        let marca = marca_decimal();
        let corpo = match usize::try_from(expoente) {
            Ok(e) if e >= algarismos => cientifica(digitos, expoente),
            Ok(e) if digitos.len() <= e + 1 => format!("{digitos:0<largura$}", largura = e + 1),
            Ok(e) => format!("{}{marca}{}", &digitos[..=e], &digitos[e + 1..]),
            Err(_) if expoente < -5 => cientifica(digitos, expoente),
            Err(_) => {
                let zeros = "0".repeat(expoente.unsigned_abs() as usize - 1);
                format!("0{marca}{zeros}{digitos}")
            }
        };
        format!("{sinal}{corpo}")
    }
}

/// Quantos algarismos de `valor` ± `erro` são certos: os que ficam até a menor
/// potência de dez a partir de 2·`erro`. Zero quer dizer que só o arredondamento
/// para uma unidade dessa casa se salva. `None` quando nada se salva.
pub(crate) fn algarismos_certos(valor: f64, erro: f64) -> Option<usize> {
    let ultima_casa = (2.0 * erro).log10().ceil();
    let certos = valor.abs().log10().floor() - ultima_casa + 1.0;
    if certos >= 1.0 {
        return Some(certos as usize);
    }
    (valor.abs() >= 10_f64.powf(ultima_casa) / 2.0).then_some(0)
}

/// Como [`numero`], mas arredondado na casa que o erro absoluto `erro` garante:
/// a menor potência de dez a partir de 2·`erro`. Se nada sobra acima dela, é 0.
#[must_use]
pub fn numero_com_erro(valor: f64, erro: f64, algarismos: usize) -> String {
    if erro <= 0.0 || valor == 0.0 || !erro.is_finite() || !valor.is_finite() {
        return numero(valor, algarismos);
    }
    match algarismos_certos(valor, erro) {
        Some(0) => numero(unidade_garantida(valor, erro), 1),
        Some(certos) => numero(valor, algarismos.min(certos)),
        None => "0".to_owned(),
    }
}

/// Uma unidade da última casa que o erro garante, com o sinal de `valor`.
pub(crate) fn unidade_garantida(valor: f64, erro: f64) -> f64 {
    10_f64.powf((2.0 * erro).log10().ceil()).copysign(valor)
}

fn cientifica(digitos: &str, expoente: i32) -> String {
    let (inteiro, resto) = digitos.split_at(1);
    let marca = if resto.is_empty() {
        String::new()
    } else {
        marca_decimal().to_string()
    };
    format!("{inteiro}{marca}{resto}e{expoente}").replace('-', "−")
}

/// Separa os milhares: ponto em português e vírgula em inglês. Recebe só dígitos.
#[must_use]
pub fn milhar(digitos: &str) -> String {
    let total = digitos.chars().count();
    let mut saida = String::with_capacity(total + total / 3);
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (total - i).is_multiple_of(3) {
            saida.push(frase('.', ','));
        }
        saida.push(c);
    }
    saida
}

/// Lê um campo numérico. `campo` é o rótulo que aparece na mensagem de erro.
///
/// Aceita também `1,5e−7`, que é como [`para_campo`] escreve valores extremos.
///
/// # Errors
/// Campo vazio, ponto no lugar da vírgula, letra ou número que não cabe em `f64`.
pub fn ler_numero(campo: &str, texto: &str) -> Result<f64, Erro> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(Erro(frase(
            format!("Preencha o campo “{campo}”"),
            format!("Fill in the field “{campo}”"),
        )));
    }
    if texto.contains(frase('.', ',')) {
        return Err(Erro(frase(
            format!("No campo “{campo}”, use vírgula nas casas decimais e não separe os milhares"),
            format!(
                "In the field “{campo}”, use a point for decimals and do not separate thousands"
            ),
        )));
    }
    let invalido = || {
        Erro(frase(
            format!("O campo “{campo}” pede um número, como 2,5"),
            format!("The field “{campo}” takes a number, like 2.5"),
        ))
    };
    if !texto
        .chars()
        .all(|c| c.is_ascii_digit() || c == marca_decimal() || matches!(c, '-' | '−' | '+' | 'e'))
    {
        return Err(invalido());
    }
    let valor: f64 = texto
        .replace(marca_decimal(), ".")
        .replace('−', "-")
        .parse()
        .map_err(|_| invalido())?;
    if valor.is_finite() {
        // Somar zero tira o sinal de −0.
        Ok(valor + 0.0)
    } else {
        Err(Erro(frase(
            format!("O número no campo “{campo}” é grande demais"),
            format!("The number in the field “{campo}” is too large"),
        )))
    }
}

/// Valor da memória ou de Ans escrito do jeito que o campo aceita de volta,
/// sem perder nenhum algarismo.
///
/// Em campo de texto livre, a potência de dez sai como conta e tudo o que não
/// é um número simples vai entre parênteses, para caber em qualquer ponto da
/// expressão: `(−3)`, `(1,5×10^−7)`.
#[must_use]
pub fn para_campo(valor: f64, tipo: TipoCampo) -> String {
    if !valor.is_finite() {
        return String::new();
    }
    if valor == 0.0 {
        return "0".to_owned();
    }
    let simples = (1e-5..1e15).contains(&valor.abs());
    // As duas formas do Rust dão o texto mais curto que volta ao mesmo f64.
    let texto = if simples {
        format!("{valor}")
    } else {
        format!("{valor:e}")
    }
    .replace('.', &marca_decimal().to_string())
    .replace('-', "−");
    match tipo {
        TipoCampo::Numero => texto,
        TipoCampo::Texto if simples && valor > 0.0 => texto,
        TipoCampo::Texto => format!("({})", texto.replace('e', "×10^")),
    }
}

/// Fração irredutível de um valor cujo único erro é o arredondamento.
/// Para o resultado de uma conta, use [`fracao_com_erro`].
#[must_use]
pub fn fracao(valor: f64) -> Option<String> {
    fracao_com_erro(valor, f64::EPSILON * valor.abs())
}

/// Fração irredutível que cabe em `valor` ± `erro`, ou `None` se ele for
/// inteiro ou se o erro deixar dúvida sobre qual fração é.
///
/// Frações contínuas: Knuth, *The Art of Computer Programming*, vol. 2, 4.5.3.
#[must_use]
pub fn fracao_com_erro(valor: f64, erro: f64) -> Option<String> {
    let alvo = valor.abs();
    if !alvo.is_finite() || alvo.fract() == 0.0 {
        return None;
    }
    // Há menos de K² frações com denominador até K em cada unidade, e duas
    // delas distam pelo menos 1/K². Com erro·K² até 1e-4, só uma pode cair na
    // faixa, e a chance de uma cair por acaso fica perto de 1 em 10 mil.
    let maior_denominador = (1e-4 / erro).sqrt().min(1e5);
    let (mut h0, mut h1, mut k0, mut k1) = (0.0_f64, 1.0_f64, 1.0_f64, 0.0_f64);
    let mut resto = alvo;
    for _ in 0..20 {
        let q = resto.floor();
        (h0, h1) = (h1, q.mul_add(h1, h0));
        (k0, k1) = (k1, q.mul_add(k1, k0));
        if k1 > maior_denominador {
            return None;
        }
        // |valor − h/k| <= erro, sem a divisão, que arredondaria.
        if alvo.mul_add(k1, -h1).abs() <= erro * k1 {
            let sinal = if valor < 0.0 { "−" } else { "" };
            return (k1 > 1.0).then(|| format!("{sinal}{h1:.0}/{k1:.0}"));
        }
        resto = (resto - q).recip();
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn numero_no_visor() {
        for (valor, esperado) in [
            (0.0, "0"),
            (-0.0, "0"),
            (14.0, "14"),
            (-4.0, "−4"),
            (0.1 + 0.2, "0,3"),
            (10.0 / 21.0, "0,4761904762"),
            (1_234_567.891, "1234567,891"),
            (100.0, "100"),
            (9_999_999_999.0, "9999999999"),
            (9_999_999_999.7, "1e10"),
            (1.5e20, "1,5e20"),
            (-1.5e-20, "−1,5e−20"),
            (0.000_01, "0,00001"),
            (0.000_009_999_999_999_99, "0,00001"),
            (0.000_009_5, "9,5e−6"),
            (1.2345e-8, "1,2345e−8"),
            (6.220_960_574_271_784e-16, "6,220960574e−16"),
            (5e-324, "4,940656458e−324"),
            (f64::MAX, "1,797693135e308"),
        ] {
            assert_eq!(numero(valor, ALGARISMOS_VISOR), esperado, "{valor:e}");
        }
    }

    #[test]
    fn erro_corta_algarismos() {
        for (valor, erro, esperado) in [
            (0.099_999_999_976_7, 6e-11, "0,1"),
            (1.234_567_891_234, 0.0, "1,234567891"),
            (1.234_567_891_234, 1e-16, "1,234567891"),
            (1.234_567_891_234, 4e-4, "1,235"),
            (1.234_567_891_234, 50.0, "0"),
            (0.093_75, 0.016, "0,1"),
            (-0.093_75, 0.016, "−0,1"),
            (0.03, 0.016, "0"),
            (0.96, 0.04, "1"),
            (0.0, 1e-3, "0"),
            (5e-324, 5e-324, "1e−323"),
        ] {
            assert_eq!(
                numero_com_erro(valor, erro, 10),
                esperado,
                "{valor} ± {erro}"
            );
        }
    }

    #[test]
    fn decimal_arredonda_o_meio_para_cima() {
        for (digitos, algarismos, esperado) in [
            ("12345", 4, ("1235", 0)),
            ("12344", 4, ("1234", 0)),
            ("1995", 3, ("2", 0)),
            ("9995", 3, ("1", 1)),
            ("5", 0, ("1", 1)),
            ("0012", 9, ("12", -2)),
            ("000", 9, ("", 0)),
            ("1300", 9, ("13", 0)),
        ] {
            let d = Decimal::novo(true, digitos, 0).arredondado(algarismos);
            assert_eq!((d.digitos.as_str(), d.expoente), esperado, "{digitos}");
        }
        assert_eq!(Decimal::novo(true, "125", -3).valor(), -0.00125);
        assert_eq!(Decimal::novo(false, "0", 0).valor(), 0.0);
        assert_eq!(Decimal::de_f64(-0.05, 3).escrever(3), "−0,05");
    }

    #[test]
    fn numero_nunca_mostra_nan_ou_inf() {
        for valor in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(numero(valor, 10), "indefinido");
        }
        // Algarismos fora da faixa não quebram.
        assert_eq!(numero(123.0, 0), "1e2");
        assert_eq!(numero(0.5, 999), "0,5");
    }

    #[test]
    fn ponto_de_milhar() {
        for (digitos, esperado) in [
            ("", ""),
            ("0", "0"),
            ("999", "999"),
            ("1000", "1.000"),
            ("50063860", "50.063.860"),
            ("100000", "100.000"),
        ] {
            assert_eq!(milhar(digitos), esperado);
        }
    }

    #[test]
    fn leitura_de_campo() {
        for (texto, esperado) in [
            ("5", 5.0),
            (" 2,5 ", 2.5),
            (",5", 0.5),
            ("5,", 5.0),
            ("-3", -3.0),
            ("−3,25", -3.25),
            ("1,5e−7", 1.5e-7),
        ] {
            assert_eq!(ler_numero("n", texto), Ok(esperado), "{texto}");
        }
        assert!(ler_numero("n", "−0").is_ok_and(f64::is_sign_positive));
    }

    #[test]
    fn leitura_de_campo_explica_o_erro() {
        for (texto, parte) in [
            ("", "Preencha"),
            ("  ", "Preencha"),
            ("1.5", "vírgula"),
            ("1.000", "vírgula"),
            ("abc", "número"),
            ("NaN", "número"),
            ("inf", "número"),
            (",", "número"),
            ("−", "número"),
            ("1,2,3", "número"),
            ("1e", "número"),
            ("٣", "número"),
            ("1e999", "grande demais"),
        ] {
            let erro = ler_numero("média", texto).unwrap_err().0;
            assert!(
                erro.contains(parte) && erro.contains("média"),
                "{texto}: {erro}"
            );
        }
    }

    #[test]
    fn para_campo_numerico_volta_igual() {
        for valor in valores() {
            let texto = para_campo(valor, TipoCampo::Numero);
            let volta = ler_numero("x", &texto).unwrap();
            assert_eq!(
                volta.to_bits(),
                (valor + 0.0).to_bits(),
                "{valor:e} → {texto}"
            );
        }
        assert_eq!(para_campo(f64::NAN, TipoCampo::Numero), "");
        assert_eq!(para_campo(f64::INFINITY, TipoCampo::Texto), "");
    }

    #[test]
    fn para_campo_de_texto_volta_igual() {
        let ler = |texto: &str| crate::expressao::resolver(texto, None).unwrap().valor;
        for valor in valores() {
            let texto = para_campo(valor, TipoCampo::Texto);
            assert_eq!(
                ler(&texto).to_bits(),
                (valor + 0.0).to_bits(),
                "{valor:e} → {texto}"
            );
            // O texto inserido vale como um número só em qualquer lugar da conta.
            assert_eq!(ler(&format!("1^{texto}")), 1.0, "{texto}");
            assert_eq!(
                ler(&format!("{texto}^1")).to_bits(),
                (valor + 0.0).to_bits()
            );
            assert_eq!(ler(&format!("0−{texto}")), 0.0 - valor, "{texto}");
            // Perto de 5e−324 o f64 já não guarda nem um algarismo certo.
            if valor.abs() > 1e-300 {
                assert_eq!(ler(&format!("{texto}÷{texto}")), 1.0, "{texto}");
            }
        }
        assert_eq!(para_campo(1.5e-7, TipoCampo::Texto), "(1,5×10^−7)");
        assert_eq!(
            ler(&format!("{}^2", para_campo(-3.0, TipoCampo::Texto))),
            9.0
        );
        assert_eq!(
            ler(&format!("2^{}", para_campo(-3.0, TipoCampo::Texto))),
            0.125
        );
    }

    /// Valores de borda e uma varredura de padrões de bits, sempre a mesma.
    fn valores() -> Vec<f64> {
        let mut lista = vec![
            0.0,
            -0.0,
            1.0,
            -3.0,
            0.1,
            0.1 + 0.2,
            1.5e-7,
            -1.5e-7,
            1e15,
            1e-5,
            999_999_999_999_999.9,
            6.220_960_574_271_784e-16,
            f64::MAX,
            f64::MIN,
            f64::MIN_POSITIVE,
            5e-324,
        ];
        let mut bits = 0x9E37_79B9_7F4A_7C15_u64;
        for _ in 0..3000 {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            // Metade em qualquer ordem de grandeza, metade perto do dia a dia.
            lista.push(f64::from_bits(bits));
            lista.push((bits >> 11) as f64 / 1e12 - 4000.0);
        }
        lista.retain(|v| v.is_finite());
        lista
    }

    #[test]
    fn fracoes() {
        for (valor, esperado) in [
            (10.0 / 21.0, Some("10/21")),
            (-0.5, Some("−1/2")),
            (0.1 + 0.2, Some("3/10")),
            (1_234_567.25, Some("4938269/4")),
            (3.0, None),
            (0.0, None),
            (std::f64::consts::PI, None),
            (std::f64::consts::SQRT_2, None),
            (6.2e-16, None),
            // Perto de 1/100000, mas não é.
            (1.000_000_01e-5, None),
            (12_345_678.901_234, None),
            (f64::NAN, None),
            (f64::INFINITY, None),
        ] {
            assert_eq!(fracao(valor).as_deref(), esperado, "{valor}");
        }
        for (valor, erro, esperado) in [
            (1.0 - 0.99999, 1.2e-16, Some("1/100000")),
            (0.375, 0.0, Some("3/8")),
            // Exato, e por isso não é 1/3.
            (1.0 / 3.0, 0.0, None),
            (0.125, 0.0625, None),
            (0.8, 6e-5, None),
            (0.5, f64::INFINITY, None),
        ] {
            assert_eq!(fracao_com_erro(valor, erro).as_deref(), esperado, "{valor}");
        }
    }
}
