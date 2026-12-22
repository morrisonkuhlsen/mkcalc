//! O passo a passo: cada conta do jeito que se refaz à mão.
//!
//! O que se vê precisa chegar ao resultado. Por isso um valor com resto muito
//! pequeno aparece aberto, como `1 − 6,2e−16`; uma subtração que cancela os
//! primeiros algarismos mostra mais deles; e, se nem assim couber, o título diz.

use super::racional::Racional;
use super::valor::Valor;
use super::{Arvore, Contagem, Funcao, No, Operacao};
use crate::formato::{Decimal, algarismos_certos, unidade_garantida};
use crate::idioma::{frase, separador};
use crate::modo::Passo;

/// O máximo que não mostra o ruído do binário e ainda deixa refazer a conta.
const ALGARISMOS: usize = 15;
/// Até aqui um decimal exato aparece inteiro.
const ALGARISMOS_EXATOS: usize = 25;
/// Até aqui se abrem os números de uma subtração que cancela.
const ALGARISMOS_ABERTOS: usize = 40;
/// Resto menor que esta parte do total aparece separado: dos 15 algarismos, só
/// uns 3 seriam dele.
const RESTO_SEPARADO: f64 = 1e-12;
/// Diferença aceita entre a conta refeita e o resultado: a do visor.
const FOLGA: f64 = 1e-10;

/// Um valor escrito para os passos.
#[derive(Debug, Clone)]
pub struct Escrito {
    pub texto: String,
    /// É uma soma: vai entre parênteses dentro de outra conta.
    composto: bool,
    /// Nenhum algarismo é garantido.
    incerto: bool,
    /// Os números que o texto mostra; o valor lido é a soma deles.
    partes: Vec<Decimal>,
}

impl Escrito {
    fn simples(decimal: Decimal, algarismos: usize) -> Self {
        Self {
            texto: decimal.escrever(algarismos),
            composto: false,
            incerto: false,
            partes: vec![decimal],
        }
    }

    fn exato(fracao: &Racional) -> Self {
        let (decimal, inteiro) = fracao.decimal(ALGARISMOS_EXATOS);
        if inteiro {
            Self::simples(decimal, ALGARISMOS_EXATOS)
        } else {
            Self::simples(fracao.decimal(ALGARISMOS).0, ALGARISMOS)
        }
    }

    /// Número com erro, só com os algarismos garantidos.
    fn com_erro(valor: f64, erro: f64) -> Self {
        match algarismos_certos(valor, erro) {
            Some(0) => Self::simples(Decimal::de_f64(unidade_garantida(valor, erro), 1), 1),
            Some(certos) => {
                let certos = certos.min(ALGARISMOS);
                Self::simples(Decimal::de_f64(valor, certos), certos)
            }
            None => Self {
                incerto: true,
                ..Self::simples(Decimal::de_f64(valor, 1), 1)
            },
        }
    }

    /// O valor num número só, como no visor.
    pub fn novo(valor: &Valor) -> Self {
        if let Some(fracao) = valor.fracao() {
            return Self::exato(fracao);
        }
        let total = valor.total();
        Self::com_erro(total.valor, total.erro)
    }

    /// Para uma conta do meio: o resto que quase some no arredondamento aparece
    /// à parte, porque uma conta adiante pode precisar dele.
    pub fn no_meio(valor: &Valor) -> Self {
        let resto = valor.partes().1.valor.abs();
        let some = valor.fracao().is_none() && resto < RESTO_SEPARADO * valor.total().valor.abs();
        some.then(|| Self::separado(valor))
            .flatten()
            .unwrap_or_else(|| Self::novo(valor))
    }

    /// A parte exata e o resto, cada um com os seus algarismos.
    fn separado(valor: &Valor) -> Option<Self> {
        let (exata, resto) = valor.partes();
        let certos = algarismos_certos(resto.valor, resto.erro)?;
        let (inteira, cabe) = exata.decimal(ALGARISMOS_EXATOS);
        if exata.e_zero() || !cabe || certos == 0 {
            return None;
        }
        let inteira = Self::simples(inteira, ALGARISMOS_EXATOS);
        let modulo = Self::com_erro(resto.valor.abs(), resto.erro);
        let negativo = resto.valor < 0.0;
        let sinal = if negativo { '−' } else { '+' };
        let mut partes = inteira.partes;
        partes.extend(modulo.partes.into_iter().map(|p| Decimal { negativo, ..p }));
        Some(Self {
            texto: format!("{} {sinal} {}", inteira.texto, modulo.texto),
            composto: true,
            incerto: false,
            partes,
        })
    }

    /// Com mais algarismos, ou com o resto à parte.
    fn aberto(&self, valor: &Valor) -> Self {
        match valor.fracao() {
            Some(fracao) => Self::simples(fracao.decimal(ALGARISMOS_ABERTOS).0, ALGARISMOS_ABERTOS),
            None => Self::separado(valor).unwrap_or_else(|| self.clone()),
        }
    }

    fn lido(&self) -> Racional {
        self.partes.iter().fold(Racional::natural(0), |t, parte| {
            t.mais(&Racional::de_decimal(parte))
        })
    }

    /// Como operando em que uma soma mudaria a ordem das contas.
    fn fator(&self) -> String {
        if self.composto {
            format!("({})", self.texto)
        } else {
            self.texto.clone()
        }
    }

    /// Onde também o sinal ou o expoente mudaria a leitura.
    fn preso(&self) -> String {
        if self.composto || self.texto.starts_with('−') || self.texto.contains('e') {
            format!("({})", self.texto)
        } else {
            self.texto.clone()
        }
    }
}

/// Se a soma dos números escritos chega ao resultado, no que o visor mostra.
fn chega(a: &Escrito, b: &Escrito, soma: bool, resultado: &Valor) -> bool {
    let (a, b) = (a.lido(), b.lido());
    let refeita = if soma { a.mais(&b) } else { a.menos(&b) };
    if let Some(fracao) = resultado.fracao() {
        // Pela razão: a própria diferença pode ser pequena demais para um f64.
        let relativa = fracao
            .inverso()
            .map(|inverso| refeita.menos(fracao).vezes(&inverso));
        return relativa.is_none_or(|r| r.para_f64().0.abs() <= FOLGA);
    }
    let total = resultado.total();
    let distancia = refeita.menos(&Racional::de_f64(total.valor)).para_f64().0;
    distancia.abs() <= FOLGA * total.valor.abs() + 2.0 * total.erro
}

/// Título e conta de uma soma ou subtração.
fn descrever_soma(
    soma: bool,
    [a, b]: [&Valor; 2],
    [ea, eb]: [&Escrito; 2],
    resultado: &Valor,
    escrito: &Escrito,
) -> (String, String) {
    let titulo = if soma {
        frase("Some", "Add")
    } else {
        frase("Subtraia", "Subtract")
    };
    let sinal = if soma { '+' } else { '−' };
    let conta = |a: &Escrito, b: &Escrito| format!("{} {sinal} {}", a.texto, b.preso());

    let (va, vb, vr) = (a.total().valor, b.total().valor, resultado.total().valor);
    let maior = va.abs().max(vb.abs());
    // Sem cancelamento, os 15 algarismos bastam.
    let cancelou = resultado.sinal() != Some(0) && vr.abs() < 1e-4 * maior;
    if cancelou && !chega(ea, eb, soma, resultado) {
        let (aa, ab) = (ea.aberto(a), eb.aberto(b));
        if chega(&aa, &ab, soma, resultado) {
            return (titulo.to_owned(), conta(&aa, &ab));
        }
        return (
            frase(
                format!("{titulo}: a diferença está em algarismos que não cabem aqui"),
                format!("{titulo}: the difference is in digits that do not fit here"),
            ),
            conta(ea, eb),
        );
    }
    let absorvida = (escrito.texto == ea.texto && vb != 0.0)
        || (escrito.texto == eb.texto && soma && va != 0.0);
    if absorvida {
        return (
            frase(
                format!("{titulo}: a parcela menor não chega aos algarismos mostrados"),
                format!("{titulo}: the smaller term does not reach the digits shown"),
            ),
            conta(ea, eb),
        );
    }
    (titulo.to_owned(), conta(ea, eb))
}

impl Arvore {
    /// O passo de um nó. `None` para o que não é conta.
    pub fn descrever(
        &self,
        no: &No,
        valores: &[Valor],
        escritos: &[Escrito],
        resultado: &Valor,
        escrito: &Escrito,
    ) -> Option<Passo> {
        let texto = |i: &usize| escritos[*i].texto.as_str();
        let fator = |i: &usize| escritos[*i].fator();
        let preso = |i: &usize| escritos[*i].preso();
        let (mut titulo, conta) = match no {
            No::Numero(_) | No::Constante(_) | No::Ans => return None,
            No::Oposto(i) if matches!(self.nos[*i], No::Numero(_)) => return None,
            No::Cientifico { texto, .. } => (frase("Aplique a potência de dez", "Apply the power of ten").to_owned(), texto.clone()),
            No::Oposto(i) => (frase("Troque o sinal", "Change the sign").to_owned(), format!("−({})", texto(i))),
            No::Fatorial(i) => (frase("Calcule o fatorial", "Compute the factorial").to_owned(), format!("{}!", preso(i))),
            No::Binaria(operacao, a, b) => match operacao {
                Operacao::Soma | Operacao::Subtracao => descrever_soma(
                    *operacao == Operacao::Soma,
                    [&valores[*a], &valores[*b]],
                    [&escritos[*a], &escritos[*b]],
                    resultado,
                    escrito,
                ),
                Operacao::Produto => (
                    frase("Multiplique", "Multiply").to_owned(),
                    format!("{} × {}", fator(a), preso(b)),
                ),
                Operacao::Divisao => (frase("Divida", "Divide").to_owned(), format!("{} ÷ {}", fator(a), preso(b))),
                Operacao::Potencia => (
                    frase("Calcule a potência", "Compute the power").to_owned(),
                    format!("{}^{}", preso(a), preso(b)),
                ),
            },
            No::Funcao(f, i) => (
                match f {
                    Funcao::Ln if texto(i) == "1" && resultado.sinal() != Some(0) => {
                        frase("Calcule o logaritmo natural: o que passa de 1 não cabe aqui", "Take the natural logarithm: the part beyond 1 does not fit here")
                    }
                    Funcao::Raiz => frase("Tire a raiz quadrada", "Take the square root"),
                    Funcao::Ln => frase("Calcule o logaritmo natural", "Take the natural logarithm"),
                    Funcao::Exp => frase("Eleve e ao valor", "Raise e to the value"),
                    Funcao::Phi if escrito.composto => {
                        frase("Ache a área à esquerda na normal padrão: 1 menos a área à direita, calculada direto", "Find the area to the left under the standard normal: 1 minus the area to the right, computed directly")
                    }
                    Funcao::Phi => frase("Ache a área à esquerda na normal padrão", "Find the area to the left under the standard normal"),
                }
                .to_owned(),
                format!("{}({})", f.nome(), texto(i)),
            ),
            No::Contagem(c, n, k) => (
                match c {
                    Contagem::Combinacao => frase("Conte as combinações", "Count the combinations"),
                    Contagem::Arranjo => frase("Conte os arranjos", "Count the arrangements"),
                    Contagem::ComRepeticao => frase("Conte as combinações com repetição", "Count the combinations with repetition"),
                }
                .to_owned(),
                format!("{}({}{} {})", c.nome(), texto(n), separador(), texto(k)),
            ),
        };
        let conta = if escrito.incerto && resultado.total().erro <= f64::MIN_POSITIVE {
            frase(
                format!("{conta} é pequeno demais para escrever: quase 0"),
                format!("{conta} is too small to write: almost 0"),
            )
        } else if escrito.incerto && escrito.texto == "0" {
            frase(
                format!("{conta}: os algarismos se cancelaram, e não se sabe se sobra algo"),
                format!(
                    "{conta}: the digits cancelled out, and whether anything is left is unknown"
                ),
            )
        } else if escrito.incerto {
            format!("{conta} ≈ {}", escrito.texto)
        } else {
            if escrito.texto == "0" && resultado.sinal() != Some(0) {
                titulo.push_str(frase(
                    ": o resultado é pequeno demais para mostrar",
                    ": the result is too small to show",
                ));
            }
            format!("{conta} = {}", escrito.texto)
        };
        Some(Passo { titulo, conta })
    }
}
