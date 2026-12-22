//! O valor de um nó: uma parte exata em fração e um resto em `f64` com erro.
//!
//! Somar as partes exatas à parte faz com que o resto pequeno sobreviva ao
//! cancelamento: Φ(8) é 1 − 6,2×10⁻¹⁶, e 1 − Φ(8) devolve o resto intacto.

use super::medida::{Medida, meia_ulp};
use super::racional::Racional;
use crate::idioma::frase;
use crate::inteiro::Inteiro;
use crate::modo::Erro;

pub const SEM_ALGARISMOS: &str =
    "A conta perdeu todos os algarismos certos: reescreva sem subtrair valores quase iguais";

pub const PEQUENO_DEMAIS: &str =
    "Há um valor pequeno demais na conta: mais perto de zero que 10^−300, ele não dá para calcular";

pub fn sem_algarismos() -> &'static str {
    frase(
        SEM_ALGARISMOS,
        "The calculation lost all its correct digits: rewrite it without subtracting nearly equal values",
    )
}

pub fn pequeno_demais() -> &'static str {
    frase(
        PEQUENO_DEMAIS,
        "A value in the calculation is too small: closer to zero than 10^−300, it cannot be computed",
    )
}

/// Dígitos do numerador ou do denominador. Acima disto a fração vira `f64` com
/// erro, para o tempo não crescer sem limite. Com 1250, qualquer decimal que
/// cabe no texto é exato, e o mdc ainda leva poucos microssegundos.
const MAIS_DIGITOS: usize = 1250;

/// Até este expoente a potência de um valor com resto é feita por produtos.
const MAIOR_EXPOENTE_POR_PRODUTOS: u64 = 1000;

fn erro<T>(mensagem: &str) -> Result<T, Erro> {
    Err(Erro(mensagem.to_owned()))
}

/// Vale `exata + resto`, a menos do erro do resto.
#[derive(Debug, Clone, PartialEq)]
pub struct Valor {
    exata: Racional,
    /// Zero sem erro quer dizer que o valor é exato.
    resto: Medida,
    /// A soma das duas partes em `f64`, com o erro total.
    total: Medida,
}

fn medir(r: &Racional) -> Medida {
    let (valor, exato) = r.para_f64();
    let erro = if exato { 0.0 } else { meia_ulp(valor) };
    Medida { valor, erro }
}

fn somar(exata: &Racional, resto: Medida) -> Medida {
    if resto == Medida::ZERO {
        return medir(exata);
    }
    if exata.e_zero() {
        return resto;
    }
    let parte = medir(exata);
    let soma = parte.mais(resto);
    let cancelou = soma.valor.abs() < parte.valor.abs() / 2.0;
    if parte.erro == 0.0 || !cancelou || !resto.valor.is_finite() {
        return soma;
    }
    // Houve cancelamento: o arredondamento da parte exata pesaria no resultado.
    let junta = medir(&exata.mais(&Racional::de_f64(resto.valor)));
    Medida {
        valor: junta.valor,
        erro: (junta.erro + resto.erro) * (1.0 + 4.0 * f64::EPSILON),
    }
}

impl Valor {
    pub fn exato(exata: Racional) -> Self {
        Self::novo(exata, Medida::ZERO)
    }

    pub fn natural(valor: u64) -> Self {
        Self::exato(Racional::natural(valor))
    }

    pub fn aproximado(resto: Medida) -> Self {
        Self::novo(Racional::natural(0), resto)
    }

    fn novo(exata: Racional, resto: Medida) -> Self {
        let total = somar(&exata, resto);
        if exata.digitos() > MAIS_DIGITOS {
            return Self {
                exata: Racional::natural(0),
                resto: total,
                total,
            };
        }
        Self {
            exata,
            resto,
            total,
        }
    }

    pub fn total(&self) -> Medida {
        self.total
    }

    pub fn partes(&self) -> (&Racional, Medida) {
        (&self.exata, self.resto)
    }

    /// A fração, se o valor é exato.
    pub fn fracao(&self) -> Option<&Racional> {
        (self.resto == Medida::ZERO).then_some(&self.exata)
    }

    fn e_um(&self) -> bool {
        self.fracao().is_some_and(Racional::e_um)
    }

    pub fn sinal(&self) -> Option<i8> {
        match self.fracao() {
            Some(f) if f.e_zero() => Some(0),
            Some(f) => Some(if f.negativo() { -1 } else { 1 }),
            // Com o resto, um total zero e sem erro não quer dizer nada.
            None => self.total.sinal().filter(|s| *s != 0),
        }
    }

    /// Por que o sinal não se sabe: fim da faixa do `f64` ou cancelamento.
    fn sem_sinal(&self) -> &'static str {
        if self.total.erro <= f64::MIN_POSITIVE {
            pequeno_demais()
        } else {
            sem_algarismos()
        }
    }

    /// Não é zero, mas em `f64` seria: uma função dele sairia errada.
    fn some_em_f64(&self) -> bool {
        self.total.valor == 0.0 && self.sinal() != Some(0)
    }

    /// O inteiro que este número é, a menos do erro.
    fn inteiro(&self) -> Option<Racional> {
        if let Some(f) = self.fracao() {
            return f.e_inteiro().then(|| f.clone());
        }
        let perto = self.total.valor.round();
        if !perto.is_finite() {
            return None;
        }
        let perto = Racional::de_f64(perto);
        // O que falta para o inteiro é uma função minúscula, como em exp(−1000):
        // quase um inteiro, e não um inteiro.
        if perto == self.exata && self.resto.erro <= f64::MIN_POSITIVE {
            return None;
        }
        // A distância pela parte exata, que o arredondamento do total esconderia.
        let distancia = somar(&self.exata.menos(&perto), self.resto);
        (distancia.valor.abs() <= distancia.erro && distancia.erro < 0.5).then_some(perto)
    }

    /// O natural até `maximo` que este número é, a menos do erro.
    pub fn natural_ate(&self, maximo: u32) -> Option<u32> {
        let inteiro = self.inteiro().filter(|n| !n.negativo())?;
        let n = u32::try_from(inteiro.partes().0.para_u64()?).ok()?;
        (n <= maximo).then_some(n)
    }

    pub fn oposto(&self) -> Self {
        Self {
            exata: self.exata.oposto(),
            resto: self.resto.oposto(),
            total: self.total.oposto(),
        }
    }

    pub fn mais(&self, outro: &Self) -> Self {
        Self::novo(self.exata.mais(&outro.exata), self.resto.mais(outro.resto))
    }

    pub fn menos(&self, outro: &Self) -> Self {
        self.mais(&outro.oposto())
    }

    /// Entre duas formas do mesmo resultado, a de menor erro.
    fn melhor(self, outro: Self) -> Self {
        // Escrito assim, um erro NaN no primeiro escolhe o segundo.
        if self.resto.erro <= outro.resto.erro {
            self
        } else {
            outro
        }
    }

    pub fn vezes(&self, outro: &Self) -> Self {
        let (a, b) = (&self.exata, &outro.exata);
        let resto = medir(a)
            .vezes(outro.resto)
            .mais(medir(b).vezes(self.resto))
            .mais(self.resto.vezes(outro.resto));
        let distribuido = Self::novo(a.vezes(b), resto);
        if self.fracao().is_some() || outro.fracao().is_some() {
            return distribuido;
        }
        // Se a parte exata e o resto quase se cancelam, juntar antes é melhor.
        distribuido.melhor(Self::aproximado(self.total.vezes(outro.total)))
    }

    pub fn dividido_por(&self, outro: &Self) -> Result<Self, Erro> {
        match outro.sinal() {
            Some(0) => {
                return erro(frase(
                    "Não dá para dividir por zero",
                    "Cannot divide by zero",
                ));
            }
            None => return erro(outro.sem_sinal()),
            Some(_) => {}
        }
        if let Some(inverso) = outro.fracao().and_then(Racional::inverso) {
            return Ok(Self::novo(
                self.exata.vezes(&inverso),
                self.resto.dividida_por(outro.total),
            ));
        }
        if self.sinal() == Some(0) {
            return Ok(Self::natural(0));
        }
        Ok(Self::aproximado(self.total.dividida_por(outro.total)))
    }

    pub fn elevado_a(&self, expoente: &Self) -> Result<Self, Erro> {
        let divisao = frase(
            "Zero com expoente negativo é divisão por zero: mude a base ou o expoente",
            "Zero with a negative exponent is a division by zero: change the base or the exponent",
        );
        if expoente.sinal() == Some(0) || self.e_um() {
            return Ok(Self::natural(1));
        }
        let inteiro = match expoente.fracao() {
            Some(f) => f.e_inteiro().then(|| f.clone()),
            // Só a base negativa precisa que o expoente quase inteiro seja inteiro.
            None if self.sinal() == Some(-1) => expoente.inteiro(),
            None => None,
        };
        match (self.sinal(), expoente.sinal()) {
            (Some(0), Some(1)) => return Ok(Self::natural(0)),
            (Some(0), Some(_)) => return erro(divisao),
            (None, Some(1)) if inteiro.is_some() => {
                let b = expoente.total.valor;
                return Ok(Self::aproximado(self.total.quase_zero_elevado_a(b)));
            }
            (Some(0) | None, _) => return erro(sem_algarismos()),
            (Some(-1), _) if inteiro.is_none() => {
                return erro(frase(
                    "Base negativa pede expoente inteiro",
                    "A negative base needs an integer exponent",
                ));
            }
            _ => {}
        }
        if let Some(n) = &inteiro
            && let Some(exata) = self.potencia_exata(n)
        {
            return Ok(Self::exato(exata));
        }

        // Pelo módulo, com o sinal à parte: em f64 um expoente grande perde a
        // paridade.
        let impar = |n: &Racional| !n.partes().0.e_par();
        let negativo = self.sinal() == Some(-1) && inteiro.as_ref().is_some_and(impar);
        let modulo = if self.total.valor < 0.0 {
            self.total.oposto()
        } else {
            self.total
        };
        let n = inteiro.as_ref().map_or(expoente.total, medir);
        let direta = Self::aproximado(modulo.elevada_a(n));
        // Perto de 1, com expoente enorme, o logaritmo guarda mais: juros de
        // 1 + 10⁻⁹ por 10⁹ períodos.
        let base = if self.total.valor < 0.0 {
            self.oposto()
        } else {
            self.clone()
        };
        let mut potencia = Self::aproximado(base.ln()?.total.vezes(n))
            .exp()
            .melhor(direta);
        if negativo {
            potencia = potencia.oposto();
        }
        Ok(match inteiro.and_then(|n| self.por_produtos(&n)) {
            Some(outra) => outra.melhor(potencia),
            None => potencia,
        })
    }

    /// `None` quando a base não é exata ou a fração passaria do tamanho.
    fn potencia_exata(&self, n: &Racional) -> Option<Racional> {
        let base = self.fracao()?;
        let modulo = n.partes().0;
        let potencia = if base.partes().0.e_um() && base.e_inteiro() {
            // ±1 aceita qualquer expoente.
            base.potencia(u32::from(!modulo.e_par()))
        } else {
            let n = u32::try_from(modulo.para_u64()?).ok()?;
            if base.log10_do_maior() * f64::from(n) > MAIS_DIGITOS as f64 {
                return None;
            }
            base.potencia(n)
        };
        if n.negativo() {
            potencia.inverso()
        } else {
            Some(potencia)
        }
    }

    /// Quadrados sucessivos, que guardam a parte exata: (1 − q)²⁰ perto de 1.
    fn por_produtos(&self, n: &Racional) -> Option<Self> {
        let mut falta = n.partes().0.para_u64()?;
        if self.exata.e_zero() || falta > MAIOR_EXPOENTE_POR_PRODUTOS {
            return None;
        }
        let mut quadrado = self.clone();
        let mut total = Self::natural(1);
        while falta > 0 {
            if falta & 1 == 1 {
                total = total.vezes(&quadrado);
            }
            falta >>= 1;
            if falta > 0 {
                quadrado = quadrado.vezes(&quadrado);
            }
        }
        if n.negativo() {
            Self::natural(1).dividido_por(&total).ok()
        } else {
            Some(total)
        }
    }

    pub fn raiz(&self) -> Result<Self, Erro> {
        match self.sinal() {
            Some(0) => return Ok(Self::natural(0)),
            Some(-1) => {
                return erro(frase(
                    "Não há raiz quadrada real de número negativo: use um valor a partir de 0",
                    "A negative number has no real square root: use a value from 0 up",
                ));
            }
            None => return erro(self.sem_sinal()),
            Some(_) => {}
        }
        Ok(match self.fracao().and_then(Racional::raiz_exata) {
            Some(raiz) => Self::exato(raiz),
            None if self.some_em_f64() => return erro(pequeno_demais()),
            None => Self::aproximado(self.total.raiz()),
        })
    }

    pub fn ln(&self) -> Result<Self, Erro> {
        match self.sinal() {
            Some(1) => {}
            Some(_) => {
                return erro(frase(
                    "ln pede um número maior que zero",
                    "ln takes a number greater than zero",
                ));
            }
            None => return erro(self.sem_sinal()),
        }
        if self.some_em_f64() {
            return erro(pequeno_demais());
        }
        if self.e_um() {
            return Ok(Self::natural(0));
        }
        let falta = somar(&self.exata.menos(&Racional::natural(1)), self.resto);
        Ok(Self::aproximado(if falta.valor.abs() < 0.5 {
            falta.ln_de_um_mais()
        } else {
            self.total.ln()
        }))
    }

    pub fn exp(&self) -> Self {
        if self.sinal() == Some(0) {
            return Self::natural(1);
        }
        if self.total.valor.abs() < 0.5 {
            return Self::novo(Racional::natural(1), self.total.exp_menos_um());
        }
        Self::aproximado(self.total.exp())
    }

    /// Área à esquerda na normal padrão. À direita de zero é 1 menos a cauda de
    /// cima, e a cauda fica inteira no resto.
    pub fn phi(&self) -> Self {
        if self.sinal() == Some(0) {
            return Self::exato(Racional::de_f64(0.5));
        }
        if self.total.valor > 0.0 {
            Self::novo(Racional::natural(1), self.total.phi_superior().oposto())
        } else {
            Self::aproximado(self.total.phi())
        }
    }

    pub fn de_inteiro(valor: Inteiro) -> Self {
        Self::exato(Racional::inteiro(valor))
    }

    /// Resultado guardado. Um decimal curto é o que se viu no visor, e vale como
    /// se fosse digitado; o resto é o `f64` mais próximo de algo que não se sabe.
    pub fn guardado(valor: f64) -> Self {
        let texto = format!("{:e}", valor.abs());
        let (mantissa, expoente) = texto.split_once('e').unwrap_or((&texto, "0"));
        let digitos: String = mantissa.chars().filter(char::is_ascii_digit).collect();
        if digitos.len() > 15 {
            return Self::aproximado(Medida::arredondada(valor));
        }
        let ultimo = expoente.parse().unwrap_or(0) - digitos.len() as i32 + 1;
        Self::exato(Racional::de_digitos(valor < 0.0, &digitos, ultimo))
    }
}
