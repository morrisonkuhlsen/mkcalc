//! Número em `f64` com o maior erro absoluto que ele pode ter.
//!
//! Análise de erro corrente: cada conta soma o erro que veio dos operandos ao
//! do seu próprio arredondamento. N. J. Higham, *Accuracy and Stability of
//! Numerical Algorithms*, 2ª ed., seção 3.3.

use crate::especiais;

const EPS: f64 = f64::EPSILON;
const MENOR: f64 = f64::from_bits(1);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medida {
    pub valor: f64,
    /// Zero quer dizer que `valor` é exato.
    pub erro: f64,
}

pub fn meia_ulp(valor: f64) -> f64 {
    let a = valor.abs();
    ((a.next_up() - a) / 2.0).min(a * EPS).max(MENOR)
}

impl Medida {
    pub const ZERO: Self = Self {
        valor: 0.0,
        erro: 0.0,
    };

    /// Junta o erro propagado ao do arredondamento da própria conta.
    fn nova(valor: f64, propagado: f64) -> Self {
        // A folga cobre o arredondamento das contas feitas com os erros, também
        // quando eles são subnormais.
        let erro = (propagado + meia_ulp(valor)) * (1.0 + 8.0 * EPS) + 2.0 * MENOR;
        Self { valor, erro }
    }

    /// Resultado de uma função da biblioteca, com erro relativo `folga`.
    fn de_funcao(valor: f64, propagado: f64, folga: f64) -> Self {
        Self::nova(valor, propagado + valor.abs() * folga)
    }

    /// `f64` mais próximo de um número que não se sabe se é exato em binário.
    pub fn arredondada(valor: f64) -> Self {
        Self {
            valor,
            erro: meia_ulp(valor),
        }
    }

    /// O sinal, se o erro não deixa dúvida: −1, 0 ou 1.
    pub fn sinal(self) -> Option<i8> {
        if self == Self::ZERO {
            Some(0)
        } else if self.valor.abs() > self.erro {
            Some(if self.valor > 0.0 { 1 } else { -1 })
        } else {
            None
        }
    }

    pub fn oposto(self) -> Self {
        Self {
            valor: -self.valor,
            ..self
        }
    }

    pub fn mais(self, outra: Self) -> Self {
        if outra == Self::ZERO {
            return self;
        }
        if self == Self::ZERO {
            return outra;
        }
        let (a, b) = (self.valor, outra.valor);
        let soma = a + b;
        // TwoSum de Knuth: `resto` é exatamente o que o arredondamento levou.
        // Higham, seção 4.3. É ele, e não meia ulp, que mede o erro da soma.
        let parte = soma - a;
        let resto = (a - (soma - parte)) + (b - parte);
        let erros = self.erro + outra.erro + resto.abs();
        let folga = if erros == 0.0 { 0.0 } else { 2.0 * MENOR };
        Self {
            valor: soma,
            erro: erros * (1.0 + 8.0 * EPS) + folga,
        }
    }

    pub fn vezes(self, outra: Self) -> Self {
        if self == Self::ZERO || outra == Self::ZERO {
            return Self::ZERO;
        }
        let (a, b) = (self.valor, outra.valor);
        let propagado = a.abs() * outra.erro + b.abs() * self.erro + self.erro * outra.erro;
        Self::nova(a * b, propagado)
    }

    /// Quem chama já sabe o sinal do divisor.
    pub fn dividida_por(self, outra: Self) -> Self {
        if self == Self::ZERO {
            return Self::ZERO;
        }
        let quociente = self.valor / outra.valor;
        let menor_divisor = outra.valor.abs() - outra.erro;
        let propagado = (self.erro + quociente.abs() * outra.erro) / menor_divisor;
        Self::nova(quociente, propagado)
    }

    /// Só para base que se sabe maior que zero.
    pub fn elevada_a(self, expoente: Self) -> Self {
        let (a, b) = (self.valor, expoente.valor);
        let valor = a.powf(b);
        // Pior variação de y·ln|x|: d(y·ln x) = y·dx/x + ln x·dy.
        let da_base = -(-self.erro / a).ln_1p() * (b.abs() + expoente.erro);
        let do_expoente = a.ln().abs() * expoente.erro;
        let relativo = (da_base + do_expoente).exp_m1();
        Self::de_funcao(valor, valor * relativo, 2.0 * EPS)
    }

    /// Base que pode ser zero ou de qualquer sinal, com expoente positivo: só se
    /// sabe que o resultado é pequeno.
    pub fn quase_zero_elevado_a(self, expoente: f64) -> Self {
        let teto = (self.valor.abs() + self.erro).powf(expoente);
        Self::de_funcao(0.0, teto, 0.0)
    }

    /// Só para valores que se sabe maiores que zero.
    pub fn raiz(self) -> Self {
        let raiz = self.valor.sqrt();
        // |√(x+d) − √x| = |d| ÷ (√(x+d) + √x) <= |d| ÷ √x.
        Self::nova(raiz, self.erro / raiz)
    }

    /// Só para valores que se sabe maiores que zero.
    pub fn ln(self) -> Self {
        let propagado = -(-self.erro / self.valor).ln_1p();
        Self::de_funcao(self.valor.ln(), propagado, 2.0 * EPS)
    }

    /// ln(1 + x), para |x| até 1/2: perto de 1 o logaritmo depende de quanto
    /// falta para 1, que o `f64` de 1 + x não guarda.
    pub fn ln_de_um_mais(self) -> Self {
        let propagado = -(-self.erro / (1.0 + self.valor)).ln_1p();
        Self::de_funcao(self.valor.ln_1p(), propagado, 2.0 * EPS)
    }

    pub fn exp(self) -> Self {
        let valor = self.valor.exp();
        Self::de_funcao(valor, valor * self.erro.exp_m1(), 2.0 * EPS)
    }

    /// eˣ − 1.
    pub fn exp_menos_um(self) -> Self {
        let propagado = self.valor.exp() * self.erro.exp_m1();
        Self::de_funcao(self.valor.exp_m1(), propagado, 2.0 * EPS)
    }

    /// Área à esquerda na normal padrão.
    pub fn phi(self) -> Self {
        self.area(especiais::phi(self.valor))
    }

    /// Área à direita, calculada direto.
    pub fn phi_superior(self) -> Self {
        self.area(especiais::phi_superior(self.valor))
    }

    fn area(self, valor: f64) -> Self {
        // A derivada é a densidade; vale a maior dentro da faixa de erro.
        let perto = (self.valor.abs() - self.erro).max(0.0);
        let densidade = (-perto * perto / 2.0).exp() / std::f64::consts::TAU.sqrt();
        // `especiais` mediu até 8,6e-16 de erro relativo.
        Self::de_funcao(valor, self.erro * densidade, 1e-15)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exata(valor: f64) -> Medida {
        Medida { valor, erro: 0.0 }
    }

    /// Entradas nas pontas da faixa de erro caem dentro da faixa do resultado.
    #[test]
    fn funcoes_propagam_o_erro() {
        type Funcao = fn(Medida) -> Medida;
        let funcoes: [(&str, Funcao); 9] = [
            ("raiz", Medida::raiz),
            ("ln", Medida::ln),
            ("exp", Medida::exp),
            ("exp_menos_um", Medida::exp_menos_um),
            ("ln_de_um_mais", Medida::ln_de_um_mais),
            ("phi", Medida::phi),
            ("phi_superior", Medida::phi_superior),
            ("cubo", |x| x.elevada_a(exata(3.0))),
            ("2^x", |x| exata(2.0).elevada_a(x)),
        ];
        for (nome, f) in funcoes {
            for valor in [1e-3, 0.5, 1.0, 2.0, 7.5, 30.0] {
                for relativo in [1e-12, 1e-6, 0.1] {
                    let erro = valor * relativo;
                    let r = f(Medida { valor, erro });
                    // Um pouco para dentro, para a ponta arredondada não sair da faixa.
                    for ponta in [valor - 0.999 * erro, valor + 0.999 * erro] {
                        let desvio = (f(exata(ponta)).valor - r.valor).abs();
                        assert!(desvio <= r.erro, "{nome}({valor} ± {erro:e})");
                    }
                }
            }
        }
    }

    #[test]
    fn sinal_so_quando_ha_certeza() {
        let m = |valor, erro| Medida { valor, erro };
        assert_eq!(Medida::ZERO.sinal(), Some(0));
        assert_eq!(m(0.0, 1e-9).sinal(), None);
        assert_eq!(m(1e-9, 1e-9).sinal(), None);
        assert_eq!(m(-2e-9, 1e-9).sinal(), Some(-1));
        // O cancelamento guarda o erro, e não vira zero exato.
        let sobra = m(2.0, 1e-15).mais(m(-2.0, 1e-15));
        assert!(sobra.valor == 0.0 && sobra.erro >= 2e-15);
    }
}
