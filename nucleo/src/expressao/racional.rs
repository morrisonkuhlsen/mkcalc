//! Fração exata com sinal, sempre irredutível.
//!
//! Soma e produto com o mdc antes da conta, para os números não crescerem à toa:
//! Knuth, *The Art of Computer Programming*, vol. 2, seção 4.5.1.

use crate::formato::Decimal;
use crate::inteiro::Inteiro;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Racional {
    /// O zero nunca é negativo.
    negativo: bool,
    numerador: Inteiro,
    /// Nunca é zero.
    denominador: Inteiro,
}

/// Divisão que se sabe exata: o divisor é um mdc do dividendo.
fn por_divisor(a: &Inteiro, divisor: &Inteiro) -> Inteiro {
    if divisor.e_um() {
        return a.clone();
    }
    a.dividir(divisor).map_or_else(|| a.clone(), |(q, _)| q)
}

impl Racional {
    /// Já irredutível.
    fn pronto(negativo: bool, numerador: Inteiro, denominador: Inteiro) -> Self {
        Self {
            negativo: negativo && !numerador.e_zero(),
            numerador,
            denominador,
        }
    }

    pub fn inteiro(valor: Inteiro) -> Self {
        Self::pronto(false, valor, Inteiro::novo(1))
    }

    pub fn natural(valor: u64) -> Self {
        Self::inteiro(Inteiro::novo(valor))
    }

    fn reduzido(negativo: bool, numerador: &Inteiro, denominador: &Inteiro) -> Self {
        let d = numerador.mdc(denominador);
        Self::pronto(
            negativo,
            por_divisor(numerador, &d),
            por_divisor(denominador, &d),
        )
    }

    /// `digitos` × 10^`expoente`, em que `expoente` é o do último dígito.
    pub fn de_digitos(negativo: bool, digitos: &str, expoente: i32) -> Self {
        let numerador = Inteiro::de_digitos(digitos);
        let escala = Inteiro::dez_elevado_a(expoente.unsigned_abs() as usize);
        if expoente >= 0 {
            Self::pronto(negativo, numerador.produto(&escala), Inteiro::novo(1))
        } else {
            Self::reduzido(negativo, &numerador, &escala)
        }
    }

    pub fn de_decimal(decimal: &Decimal) -> Self {
        let ultimo = decimal.expoente - decimal.digitos.len() as i32 + 1;
        Self::de_digitos(decimal.negativo, &decimal.digitos, ultimo)
    }

    /// O valor exato de um `f64` finito.
    pub fn de_f64(valor: f64) -> Self {
        let bits = valor.abs().to_bits();
        let campo = (bits >> 52) as i32;
        let fracao = bits & ((1 << 52) - 1);
        let (m, expoente) = if campo == 0 {
            (fracao, -1074)
        } else {
            (fracao | 1 << 52, campo - 1075)
        };
        // Sem os zeros do fim, a fração já sai irredutível.
        let zeros = m.trailing_zeros().min(63) as i32;
        let (m, expoente) = if m == 0 {
            (0, 0)
        } else {
            (m >> zeros, expoente + zeros)
        };
        let escala = Inteiro::novo(2).potencia(expoente.unsigned_abs());
        let m = Inteiro::novo(m);
        if expoente >= 0 {
            Self::pronto(valor < 0.0, m.produto(&escala), Inteiro::novo(1))
        } else {
            Self::pronto(valor < 0.0, m, escala)
        }
    }

    pub fn e_zero(&self) -> bool {
        self.numerador.e_zero()
    }

    pub fn e_um(&self) -> bool {
        !self.negativo && self.numerador.e_um() && self.denominador.e_um()
    }

    pub fn negativo(&self) -> bool {
        self.negativo
    }

    pub fn e_inteiro(&self) -> bool {
        self.denominador.e_um()
    }

    /// Módulo do numerador e denominador.
    pub fn partes(&self) -> (&Inteiro, &Inteiro) {
        (&self.numerador, &self.denominador)
    }

    /// Dígitos do maior dos dois termos.
    pub fn digitos(&self) -> usize {
        self.numerador.digitos().max(self.denominador.digitos())
    }

    /// Logaritmo decimal do maior dos dois termos, para prever potências.
    pub fn log10_do_maior(&self) -> f64 {
        self.numerador.log10().max(self.denominador.log10())
    }

    pub fn oposto(&self) -> Self {
        Self::pronto(
            !self.negativo,
            self.numerador.clone(),
            self.denominador.clone(),
        )
    }

    /// `None` para o zero.
    pub fn inverso(&self) -> Option<Self> {
        (!self.e_zero()).then(|| Self {
            negativo: self.negativo,
            numerador: self.denominador.clone(),
            denominador: self.numerador.clone(),
        })
    }

    pub fn mais(&self, outro: &Self) -> Self {
        let d = self.denominador.mdc(&outro.denominador);
        let (b, c) = (
            por_divisor(&self.denominador, &d),
            por_divisor(&outro.denominador, &d),
        );
        let (x, y) = (self.numerador.produto(&c), outro.numerador.produto(&b));
        let (negativo, soma) = if self.negativo == outro.negativo {
            (self.negativo, x.soma(&y))
        } else if let Some(diferenca) = x.subtrair(&y) {
            (self.negativo, diferenca)
        } else {
            let diferenca = y.subtrair(&x).unwrap_or_else(|| Inteiro::novo(0));
            (outro.negativo, diferenca)
        };
        if soma.e_zero() {
            return Self::natural(0);
        }
        // Só um divisor de d pode sobrar em comum.
        let sobra = soma.mdc(&d);
        Self::pronto(
            negativo,
            por_divisor(&soma, &sobra),
            b.produto(&por_divisor(&outro.denominador, &sobra)),
        )
    }

    pub fn menos(&self, outro: &Self) -> Self {
        self.mais(&outro.oposto())
    }

    pub fn vezes(&self, outro: &Self) -> Self {
        if self.e_zero() || outro.e_zero() {
            return Self::natural(0);
        }
        let d = self.numerador.mdc(&outro.denominador);
        let e = outro.numerador.mdc(&self.denominador);
        let numerador =
            por_divisor(&self.numerador, &d).produto(&por_divisor(&outro.numerador, &e));
        let denominador =
            por_divisor(&self.denominador, &e).produto(&por_divisor(&outro.denominador, &d));
        Self::pronto(self.negativo != outro.negativo, numerador, denominador)
    }

    /// Potência de termos primos entre si continua irredutível.
    pub fn potencia(&self, expoente: u32) -> Self {
        Self::pronto(
            self.negativo && expoente % 2 == 1,
            self.numerador.potencia(expoente),
            self.denominador.potencia(expoente),
        )
    }

    /// Raiz quadrada, se for racional. `None` também para negativos.
    pub fn raiz_exata(&self) -> Option<Self> {
        if self.negativo {
            return None;
        }
        Some(Self::pronto(
            false,
            self.numerador.raiz_exata()?,
            self.denominador.raiz_exata()?,
        ))
    }

    /// O `f64` mais próximo, com empate para o par, e se ele é o valor exato.
    /// Acima da faixa dá ±∞.
    pub fn para_f64(&self) -> (f64, bool) {
        let (modulo, exato) = self.numerador.razao(&self.denominador);
        (if self.negativo { -modulo } else { modulo }, exato)
    }

    /// Decimal com até `algarismos`, o meio para longe do zero, e se ele é exato.
    pub fn decimal(&self, algarismos: usize) -> (Decimal, bool) {
        // A estimativa pode errar por 1 na potência de dez exata: um dígito a
        // mais cobre isso, outro decide o arredondamento.
        let ordem = (self.numerador.log10() - self.denominador.log10()).floor();
        let casas = if self.e_zero() {
            0
        } else {
            algarismos as i32 + 1 - ordem as i32
        };
        let escala = Inteiro::dez_elevado_a(casas.unsigned_abs() as usize);
        let divisao = if casas >= 0 {
            self.numerador.produto(&escala).dividir(&self.denominador)
        } else {
            self.numerador.dividir(&self.denominador.produto(&escala))
        };
        let (quociente, resto) = divisao.unwrap_or_else(|| (Inteiro::novo(0), Inteiro::novo(0)));
        let digitos = quociente.to_string();
        let expoente = digitos.len() as i32 - 1 - casas;
        let inteiro = Decimal::novo(self.negativo, &digitos, expoente);
        let exato = resto.e_zero() && inteiro.digitos.len() <= algarismos;
        (inteiro.arredondado(algarismos), exato)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn r(p: i64, q: u64) -> Racional {
        Racional::reduzido(p < 0, &Inteiro::novo(p.unsigned_abs()), &Inteiro::novo(q))
    }

    /// Contra frações em i128, irredutíveis e com o sinal no numerador.
    #[test]
    fn contas_contra_i128() {
        fn mdc(a: i128, b: i128) -> i128 {
            if b == 0 { a.abs() } else { mdc(b, a % b) }
        }
        let confere = |obtido: &Racional, p: i128, q: i128| {
            let d = mdc(p, q) * q.signum();
            let (h, k) = obtido.partes();
            let sinal = if obtido.negativo() { "-" } else { "" };
            assert_eq!(format!("{sinal}{h}/{k}"), format!("{}/{}", p / d, q / d));
        };
        let mut estado = 0x0DDB_1A5E_5EED_u64;
        let mut sortear = |ate: i64| {
            estado ^= estado << 13;
            estado ^= estado >> 7;
            estado ^= estado << 17;
            (estado >> 11) as i64 % ate
        };
        for i in 0..20_000 {
            let ate = [10, 1000, 1_000_000_000][i % 3];
            let (a, b) = (sortear(2 * ate) - ate, 1 + sortear(ate));
            let (c, d) = (sortear(2 * ate) - ate, 1 + sortear(ate));
            let (x, y) = (r(a, b as u64), r(c, d as u64));
            let [a, b, c, d] = [a, b, c, d].map(i128::from);
            confere(&x.mais(&y), a * d + c * b, b * d);
            confere(&x.menos(&y), a * d - c * b, b * d);
            confere(&x.vezes(&y), a * c, b * d);
            if let Some(y) = y.inverso() {
                confere(&x.vezes(&y), a * d, b * c);
            }
            confere(&x.potencia(2), a * a, b * b);
            assert_eq!(
                x.vezes(&x).raiz_exata().map(|v| v.partes().0.clone()),
                Some(x.partes().0.clone())
            );
        }
    }

    #[test]
    fn f64_vai_e_volta() {
        let mut bits = 0x9E37_79B9_7F4A_7C15_u64;
        let mut casos = vec![0.0, 1.0, -0.5, 5e-324, -f64::MIN_POSITIVE, f64::MAX, 2e-310];
        for _ in 0..3000 {
            bits ^= bits << 13;
            bits ^= bits >> 7;
            bits ^= bits << 17;
            casos.push(f64::from_bits(bits));
        }
        for v in casos.into_iter().filter(|v| v.is_finite()) {
            assert_eq!(Racional::de_f64(v).para_f64(), (v, true), "{v:e}");
        }
    }

    #[test]
    fn decimais() {
        for (valor, algarismos, texto, exato) in [
            (r(10, 21), 10, "0,4761904762", false),
            (r(-1, 8), 10, "−0,125", true),
            (r(-1, 8), 2, "−0,13", false),
            (r(999_999, 1), 3, "1e6", false),
            (r(1000, 1), 10, "1000", true),
            (r(0, 1), 10, "0", true),
            (r(1, 1_000_000_000), 4, "1e−9", true),
        ] {
            let (decimal, certo) = valor.decimal(algarismos);
            assert_eq!(decimal.escrever(algarismos.max(4)), texto);
            assert_eq!(certo, exato, "{texto}");
        }
        let literal = Racional::de_digitos(false, "1250", -3);
        assert_eq!(literal, r(5, 4));
        assert_eq!(Racional::de_decimal(&literal.decimal(9).0), literal);
    }
}
