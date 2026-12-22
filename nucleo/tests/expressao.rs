//! Expressão contra uma avaliação independente, e texto hostil.
//!
//! O gerador sorteia uma árvore, escreve o texto dela e a avalia aqui, com
//! frações exatas nas contas racionais e com 256 bits nas que têm √, ln, exp,
//! Φ ou expoente não inteiro. A aritmética está em `oraculo`, sem nada do núcleo.

#![allow(clippy::unwrap_used, clippy::panic)]

mod oraculo;

use nucleo::especiais::phi_superior;
use nucleo::expressao::{Conta, com_simbolos, resolver};
use nucleo::formato::numero;
use nucleo::modo::{Entrada, Erro, Modo, Resultado, Saida};
use nucleo::modos::expressao::Expressao;

use oraculo::{Racional, Real};

struct Sorteio(u64);

impl Sorteio {
    /// xorshift64 (Marsaglia, 2003), de 0 até `limite` − 1.
    fn ate(&mut self, limite: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % limite
    }

    fn escolha<T: Copy>(&mut self, opcoes: &[T]) -> T {
        opcoes[self.ate(opcoes.len())]
    }
}

// ----------------------------------------------------------------- árvore

#[derive(Debug, Clone)]
enum No {
    /// Texto do literal e o valor exato.
    Literal(String, Racional),
    Constante(&'static str),
    Oposto(Box<No>),
    Fatorial(Box<No>),
    Binaria(char, Box<No>, Box<No>),
    Funcao(&'static str, Box<No>),
    Contagem(&'static str, Box<No>, Box<No>),
}

fn literal(s: &mut Sorteio) -> No {
    let casas = s.escolha(&[0, 0, 0, 1, 1, 2, 4]);
    let m = match s.ate(12) {
        0 => 0,
        1 => 1,
        2 => 10,
        3 => s.ate(1_000_000_000),
        4 => 10_usize.pow(s.ate(16) as u32),
        _ => s.ate(12),
    } as i128;
    let q = 10_i128.pow(casas);
    let inteiro = m / q;
    let decimal = format!("{:0largura$}", m % q, largura = casas as usize);
    let texto = match (casas, inteiro) {
        (0, _) => m.to_string(),
        (_, 0) if s.ate(2) == 0 => format!(",{decimal}"),
        _ => format!("{inteiro},{decimal}"),
    };
    No::Literal(texto, Racional::novo(m, q as u128))
}

fn natural(s: &mut Sorteio, limite: usize) -> No {
    let n = s.ate(limite) as i128;
    No::Literal(n.to_string(), Racional::novo(n, 1))
}

/// 10ᵏ, 3×10ᵏ ou n!, de 1 até perto de 10³⁰.
fn grande(s: &mut Sorteio) -> Box<No> {
    let numero = |n: usize| Box::new(No::Literal(n.to_string(), Racional::novo(n as i128, 1)));
    let potencia = Box::new(No::Binaria('^', numero(10), numero(s.ate(31))));
    match s.ate(3) {
        0 => potencia,
        1 => Box::new(No::Binaria('×', numero(3), potencia)),
        _ => Box::new(No::Fatorial(numero(s.ate(30)))),
    }
}

/// `so_racional` deixa de fora tudo o que não tem resultado exato em fração.
fn sortear(s: &mut Sorteio, nivel: u32, so_racional: bool) -> No {
    if nivel == 0 || s.ate(6) == 0 {
        return if !so_racional && s.ate(6) == 0 {
            No::Constante(s.escolha(&["π", "e"]))
        } else {
            literal(s)
        };
    }
    let filho = |s: &mut Sorteio| Box::new(sortear(s, nivel - 1, so_racional));
    match s.ate(if so_racional { 19 } else { 26 }) {
        0..=2 => No::Binaria('+', filho(s), filho(s)),
        3..=5 => No::Binaria('−', filho(s), filho(s)),
        6..=7 => No::Binaria('×', filho(s), filho(s)),
        8..=9 => No::Binaria('÷', filho(s), filho(s)),
        10 => No::Oposto(filho(s)),
        11 | 14 | 15 | 16 => {
            let mut expoente = natural(s, 7);
            if s.ate(3) == 0 {
                expoente = No::Oposto(Box::new(expoente));
            }
            No::Binaria('^', filho(s), Box::new(expoente))
        }
        // x + y − x, x − x + y e y − x + x: o cancelamento aparece sempre, e x
        // costuma ser grande perto de y.
        12 | 17 | 18 => {
            let x = if s.ate(2) == 0 { grande(s) } else { filho(s) };
            let y = filho(s);
            let conta = |sinal, a, b| Box::new(No::Binaria(sinal, a, b));
            *match s.ate(3) {
                0 => conta('−', conta('+', x.clone(), y), x),
                1 => conta('+', conta('−', x.clone(), x), y),
                _ => conta('+', conta('−', y, x.clone()), x),
            }
        }
        13 => No::Contagem(
            s.escolha(&["C", "A", "CR"]),
            Box::new(natural(s, 12)),
            Box::new(natural(s, 8)),
        ),
        19 => No::Fatorial(filho(s)),
        20 => No::Binaria('^', filho(s), filho(s)),
        _ => No::Funcao(s.escolha(&["√", "ln", "exp", "Φ"]), filho(s)),
    }
}

// ------------------------------------------------------------------ texto

/// Força da ligação: 1 soma, 2 produto, 3 sinal, 4 potência, 5 fatorial, 6 átomo.
fn forca(no: &No) -> u8 {
    match no {
        No::Binaria('+' | '−', ..) => 1,
        No::Binaria('×' | '÷', ..) => 2,
        No::Oposto(_) => 3,
        No::Binaria(..) => 4,
        No::Fatorial(_) => 5,
        _ => 6,
    }
}

fn escrever(no: &No, minima: u8, s: &mut Sorteio) -> String {
    let texto = match no {
        No::Literal(texto, _) => texto.clone(),
        No::Constante(nome) => (*nome).to_owned(),
        No::Oposto(a) => format!("{}{}", s.escolha(&["−", "-", "−+"]), escrever(a, 3, s)),
        No::Fatorial(a) => format!("{}!", escrever(a, 5, s)),
        No::Funcao(nome, a) => format!("{nome}({})", escrever(a, 1, s)),
        No::Contagem(nome, a, b) => {
            format!("{nome}({};{})", escrever(a, 1, s), escrever(b, 1, s))
        }
        No::Binaria('^', a, b) => format!("{}^{}", escrever(a, 5, s), escrever(b, 3, s)),
        No::Binaria('+', a, b) => format!("{}+{}", escrever(a, 1, s), escrever(b, 2, s)),
        No::Binaria('−', a, b) => {
            let sinal = s.escolha(&["−", "-"]);
            format!("{}{sinal}{}", escrever(a, 1, s), escrever(b, 2, s))
        }
        No::Binaria(operador, a, b) => {
            let esquerda = escrever(a, 2, s);
            if *operador == '×' && s.ate(2) == 0 {
                // Produto implícito, onde não junta dois números nem vira 1,5e3.
                let direita = escrever(b, 4, s);
                let comeca_com_digito = direita
                    .trim_start()
                    .starts_with(|c: char| c.is_ascii_digit() || c == ',');
                let numero = |c: char| c.is_ascii_digit() || c == ',' || c == 'e';
                if !(comeca_com_digito && esquerda.trim_end().ends_with(numero)) {
                    return prender(format!("{esquerda}{direita}"), 2 < minima, s);
                }
            }
            let sinal = match operador {
                '×' => s.escolha(&["×", "*"]),
                _ => s.escolha(&["÷", "/"]),
            };
            format!("{esquerda}{sinal}{}", escrever(b, 3, s))
        }
    };
    prender(texto, forca(no) < minima, s)
}

/// Parênteses onde faltam, às vezes onde sobram, e espaços ao acaso.
fn prender(texto: String, precisa: bool, s: &mut Sorteio) -> String {
    let texto = if precisa || s.ate(12) == 0 {
        format!("({texto})")
    } else {
        texto
    };
    match s.ate(12) {
        0 => format!(" {texto}"),
        1 => format!("{texto} "),
        _ => texto,
    }
}

// -------------------------------------------------------------- avaliação

const EPS: f64 = f64::EPSILON;
/// Quantas vezes o ruído estimado aqui o núcleo pode errar.
const FOLGA: f64 = 64.0;
/// Numerador e denominador maiores que isto não cabem em f64.
const MAIS_BITS: i64 = 1024;
const RECUSA: &str = "algarismos certos";

#[derive(Debug, Clone)]
struct Valor {
    /// Só contas racionais: o valor sem erro nenhum.
    exato: Option<Racional>,
    /// O valor verdadeiro, com uns 60 algarismos.
    real: Real,
    /// log₂ do erro absoluto de `real`.
    incerteza: f64,
    /// Quanto uma conta comum em f64 erraria. Zero nas racionais, que o núcleo
    /// faz exatas. Infinito quando o ruído decide o resultado.
    ruido: f64,
    /// Uma parcela que não é zero ficou abaixo da incerteza: se o resto se
    /// cancelar, este oráculo não sabe quanto sobra.
    turvo: bool,
}

#[derive(Debug, Clone, Copy)]
enum Fim {
    /// A conta tem de dar erro.
    Erro,
    /// Fora do alcance deste oráculo ou na beira da faixa de f64.
    Duvida,
}

type Avaliacao = Result<Valor, Fim>;

fn na_faixa(real: &Real) -> Result<(), Fim> {
    match real.topo() {
        1025.. => Err(Fim::Erro),
        1024 => Err(Fim::Duvida),
        _ if !real.nulo() && real.topo() < -990 => Err(Fim::Duvida),
        _ => Ok(()),
    }
}

fn racional(r: Racional) -> Avaliacao {
    let real = r.real();
    na_faixa(&real)?;
    if r.p.bits().max(r.q.bits()) > MAIS_BITS {
        return Err(Fim::Duvida);
    }
    Ok(Valor {
        exato: Some(r),
        real,
        incerteza: f64::NEG_INFINITY,
        ruido: 0.0,
        turvo: false,
    })
}

fn aproximado(real: Real, incerteza: f64, ruido: f64, turvo: bool) -> Avaliacao {
    let ruido = ruido + 4.0 * EPS * real.aproximado().abs();
    let ruido = if ruido.is_nan() { f64::INFINITY } else { ruido };
    let incerteza = incerteza.max(real.topo() as f64 - 200.0);
    // Zero a menos de uns 2⁻²⁰⁰ é zero de verdade, como em ln(e) − 1. Só vale
    // enquanto o oráculo enxerga muito mais fundo que f64.
    let some = real.topo() as f64 <= incerteza;
    let limite = if ruido.is_infinite() {
        (real.topo() as f64).max(-40.0)
    } else {
        ruido.log2().max(-900.0)
    };
    if incerteza > limite - 60.0 || (some && turvo) {
        return Err(Fim::Duvida);
    }
    let real = if some { Real::zero() } else { real };
    na_faixa(&real)?;
    Ok(Valor {
        exato: None,
        real,
        incerteza,
        ruido,
        turvo,
    })
}

/// Resultado exato de uma função, como ln(1) = 0 ou π⁰ = 1.
fn redondo(n: u32, ruido: f64) -> Avaliacao {
    Ok(Valor {
        exato: None,
        real: Real::natural(n),
        incerteza: f64::NEG_INFINITY,
        ruido: ruido + 4.0 * EPS,
        turvo: false,
    })
}

impl Valor {
    fn v(&self) -> f64 {
        self.real.aproximado()
    }

    /// Ruído ao entrar numa conta com função: o exato vira f64.
    fn entrada(&self) -> f64 {
        self.ruido.max(EPS * self.v().abs())
    }

    fn log_erro(&self) -> f64 {
        self.incerteza.max(self.real.topo() as f64 - 250.0)
    }

    /// Os algarismos se perderam no ruído de f64.
    fn perdido(&self) -> bool {
        self.exato.is_none() && self.v().abs() <= FOLGA * self.ruido
    }

    fn inteiro(&self) -> Result<Option<i128>, Fim> {
        if let Some(r) = &self.exato {
            // Inteiro que não cabe em i128: a paridade se perderia.
            if r.real().topo() > 126 {
                return Err(Fim::Duvida);
            }
            return Ok(r.inteiro());
        }
        if self.real.topo() > 50 || self.turvo {
            return Err(Fim::Duvida);
        }
        let perto = self.v().round();
        let distancia = self.real.menos(&Real::de_f64(perto));
        if distancia.topo() as f64 <= self.log_erro() + 2.0 {
            Ok(Some(perto as i128))
        } else if distancia.aproximado().abs() > FOLGA * self.ruido {
            Ok(None)
        } else {
            Err(Fim::Duvida)
        }
    }

    /// Inteiro de 0 a 1000, e se o núcleo teria como ter certeza dele.
    fn natural(&self) -> Result<u32, Fim> {
        match self.inteiro()? {
            Some(n) if (0..=1000).contains(&n) && self.ruido < 1e-3 => Ok(n as u32),
            Some(n) if (0..=1000).contains(&n) => Err(Fim::Duvida),
            _ => Err(Fim::Erro),
        }
    }
}

fn produto_de(fatores: impl Iterator<Item = (u32, u32)>) -> Avaliacao {
    let mut total = Racional::novo(1, 1);
    for (p, q) in fatores {
        total = total.vezes(&Racional::novo(p.into(), q.into()));
        // Em C(n;k) e afins o produto parcial só cresce até o fim da conta.
        if total.p.bits() > 4 * MAIS_BITS {
            return Err(Fim::Erro);
        }
    }
    racional(total)
}

fn avaliar(no: &No) -> Avaliacao {
    match no {
        No::Literal(_, r) => racional(r.clone()),
        No::Constante("π") => aproximado(Real::pi(), -250.0, 0.0, false),
        No::Constante(_) => aproximado(Real::natural(1).exp(), -230.0, 0.0, false),
        No::Oposto(a) => {
            let a = avaliar(a)?;
            Ok(Valor {
                exato: a.exato.map(Racional::oposto),
                real: a.real.oposto(),
                ..a
            })
        }
        No::Fatorial(a) => {
            let n = avaliar(a)?.natural()?;
            // 171! já passa do maior f64.
            if n > 170 {
                return Err(Fim::Erro);
            }
            produto_de((1..=n).map(|i| (i, 1)))
        }
        No::Contagem(nome, a, b) => {
            let (n, k) = (avaliar(a)?.natural()?, avaliar(b)?.natural()?);
            match *nome {
                "A" => produto_de((0..k).map(|i| (n.saturating_sub(i), 1))),
                "C" => produto_de((0..k).map(|i| (n.saturating_sub(i), i + 1))),
                _ => produto_de((0..k).map(|i| (n + i, i + 1))),
            }
        }
        No::Funcao(nome, a) => funcao(nome, &avaliar(a)?),
        No::Binaria(operador, a, b) => {
            // Um erro certo de um lado basta, mesmo com dúvida no outro.
            let (a, b) = match (avaliar(a), avaliar(b)) {
                (Ok(a), Ok(b)) => (a, b),
                (Err(Fim::Erro), _) | (_, Err(Fim::Erro)) => return Err(Fim::Erro),
                _ => return Err(Fim::Duvida),
            };
            binaria(*operador, &a, &b)
        }
    }
}

fn funcao(nome: &str, a: &Valor) -> Avaliacao {
    let sem_duvida = a.incerteza == f64::NEG_INFINITY;
    let zero = a.real.nulo() && sem_duvida;
    let um = sem_duvida && a.real.menos(&Real::natural(1)).nulo();
    match nome {
        "√" if zero || um => return redondo(u32::from(um), a.ruido),
        "ln" if um => return redondo(0, a.ruido),
        "exp" if zero => return redondo(1, a.ruido),
        _ => {}
    }
    let mut turvo = a.turvo;
    let (x, ruido, log_erro) = (a.v(), a.entrada(), a.log_erro());
    let topo = a.real.topo() as f64;
    if matches!(nome, "exp" | "Φ") && topo < -180.0 && !a.real.nulo() {
        // Em exp(x) e Φ(x) esse x some ao lado de 1 e de 1/2.
        turvo = true;
    }
    let folgado = |r: f64| if a.perdido() { f64::INFINITY } else { r };
    match nome {
        "√" | "ln" if a.real.negativo && !a.real.nulo() => {
            if a.perdido() {
                Err(Fim::Duvida)
            } else {
                Err(Fim::Erro)
            }
        }
        // O ruído pode ter deixado o radicando negativo.
        "√" if a.real.nulo() => aproximado(Real::zero(), log_erro / 2.0, f64::INFINITY, turvo),
        "√" => {
            let y = a.real.raiz();
            let incerteza = log_erro - y.topo() as f64 + 2.0;
            aproximado(y, incerteza, folgado(ruido / x.sqrt()), turvo)
        }
        "ln" if a.real.nulo() => Err(Fim::Erro),
        "ln" => {
            let incerteza = (log_erro - topo + 2.0).max(-220.0);
            aproximado(a.real.ln(), incerteza, folgado(ruido / x), turvo)
        }
        "exp" if x > 720.0 => Err(Fim::Erro),
        "exp" if x < -690.0 => Err(Fim::Duvida),
        "exp" => {
            let y = a.real.exp();
            let (topo, v) = (y.topo() as f64, y.aproximado());
            let ruido = if ruido > 0.01 {
                f64::INFINITY
            } else {
                v * ruido
            };
            aproximado(y, topo + log_erro.max(-225.0) + 1.0, ruido, turvo)
        }
        _ if x > 1000.0 => aproximado(Real::natural(1), -250.0, folgado(0.0), true),
        _ if x < -37.0 => Err(Fim::Duvida),
        _ => {
            let y = a.real.phi();
            // Na cauda o erro é relativo: φ(x) < (|x| + 1)·Φ(x).
            let escala = if x < -1.0 { y.topo() as f64 + 7.0 } else { 0.0 };
            let ruido = if x < -1.0 && ruido < 1e-3 {
                1.1 * ruido * (x.abs() + 1.0) * y.aproximado()
            } else {
                ruido
            };
            // Acima disto 1 − Φ(x) some dos 256 bits.
            aproximado(y, log_erro + escala + 1.0, ruido, turvo || x > 15.0)
        }
    }
}

fn binaria(operador: char, a: &Valor, b: &Valor) -> Avaliacao {
    let exatos = a.exato.as_ref().zip(b.exato.as_ref());
    let (ea, eb) = (a.entrada(), b.entrada());
    let (la, lb) = (a.log_erro(), b.log_erro());
    let (ta, tb) = (a.real.topo() as f64, b.real.topo() as f64);
    match operador {
        '+' | '−' => {
            let soma = operador == '+';
            if let Some((x, y)) = exatos {
                let y = if soma { y.clone() } else { y.clone().oposto() };
                return racional(x.mais(&y));
            }
            let real = if soma {
                a.real.mais(&b.real)
            } else {
                a.real.menos(&b.real)
            };
            // ln(1) e afins são exatos: a parcela pequena não some neles.
            let some = |r: &Real, erro: f64| !r.nulo() && r.topo() as f64 <= erro + 1.0;
            let corte = real.topo().max(a.real.topo()).max(b.real.topo()) as f64 - 200.0;
            let sumiu = some(&a.real, lb.max(corte)) || some(&b.real, la.max(corte));
            let turvo = a.turvo || b.turvo || sumiu;
            aproximado(real, la.max(lb) + 1.0, ea + eb, turvo)
        }
        '×' => match exatos {
            Some((x, y)) => racional(x.vezes(y)),
            None => {
                let ruido = if a.ruido.max(b.ruido).is_infinite() {
                    f64::INFINITY
                } else {
                    a.v().abs() * eb + b.v().abs() * ea + ea * eb
                };
                aproximado(
                    a.real.vezes(&b.real),
                    (la + tb).max(lb + ta) + 1.0,
                    ruido,
                    a.turvo || b.turvo,
                )
            }
        },
        '÷' if b.real.nulo() => Err(Fim::Erro),
        '÷' => match exatos {
            Some((x, y)) => racional(x.vezes(&y.clone().inverso())),
            None => {
                let real = a.real.dividido(&b.real);
                let ruido = if b.perdido() {
                    f64::INFINITY
                } else {
                    1.1 * (ea + real.aproximado().abs() * eb) / b.v().abs()
                };
                let incerteza = (la - tb + 1.0).max(ta - tb + 1.0 + lb - tb + 2.0) + 1.0;
                aproximado(real, incerteza, ruido, a.turvo || b.turvo)
            }
        },
        _ => potencia(a, b),
    }
}

fn potencia(a: &Valor, b: &Valor) -> Avaliacao {
    let exatos = a.exato.as_ref().zip(b.exato.as_ref());
    if a.real.nulo() {
        // Com ruído a base pode ter ficado negativa.
        let incerto = if a.ruido > 0.0 { f64::INFINITY } else { 0.0 };
        return match (b.real.nulo(), b.real.negativo) {
            (true, _) if exatos.is_some() => racional(Racional::novo(1, 1)),
            (true, _) => redondo(1, f64::INFINITY),
            (_, true) => Err(Fim::Erro),
            _ if exatos.is_some_and(|(_, y)| y.inteiro().is_some()) => {
                racional(Racional::novo(0, 1))
            }
            _ => aproximado(Real::zero(), -250.0, incerto, a.turvo),
        };
    }
    let sem_duvida = |x: &Valor| x.incerteza == f64::NEG_INFINITY;
    let um = sem_duvida(a) && a.real.menos(&Real::natural(1)).nulo();
    if exatos.is_none() && (um || (sem_duvida(b) && b.real.nulo())) {
        // 1^π e π⁰.
        let ruido = if a.perdido() && !um {
            f64::INFINITY
        } else {
            (b.v() * a.ruido).abs().max(b.ruido)
        };
        return redondo(1, ruido);
    }
    let inteiro = b.inteiro();
    if let (Some((x, _)), Ok(Some(n))) = (exatos, inteiro) {
        // ±1 com qualquer expoente; o resto, só enquanto cabe.
        let um = x.p.bits() == 1 && x.q.bits() == 1;
        let log2 = a.v().abs().log2() * n as f64;
        if !um && log2 > 1025.0 {
            return Err(Fim::Erro);
        }
        if !um && (n.unsigned_abs() > 1100 || log2 < -990.0) {
            return Err(Fim::Duvida);
        }
        let expoente = if um {
            n.unsigned_abs() % 2
        } else {
            n.unsigned_abs()
        } as u32;
        if (x.p.bits().max(x.q.bits()) - 1) * i64::from(expoente) > MAIS_BITS {
            return Err(Fim::Duvida);
        }
        let potencia = x.potencia(expoente);
        return racional(if n < 0 { potencia.inverso() } else { potencia });
    }
    let mut negativo = false;
    if a.real.negativo {
        if a.perdido() || b.ruido > 1e-3 {
            return Err(Fim::Duvida);
        }
        negativo = inteiro?.ok_or(Fim::Erro)? % 2 != 0;
    }
    let modulo = a.real.clone().modulo();
    let expoente = modulo.ln().vezes(&b.real);
    if expoente.aproximado() > 720.0 {
        return Err(Fim::Erro);
    }
    if expoente.aproximado() < -690.0 {
        return Err(Fim::Duvida);
    }
    let y = expoente.exp();
    let (ta, tb) = (a.real.topo() as f64, b.real.topo() as f64);
    let relativa = (a.log_erro() - ta + 2.0 + tb)
        .max(b.log_erro() + 10.0)
        .max(tb - 220.0)
        .max(-215.0);
    // Um expoente inteiro o núcleo pode tratar como exato, mas não precisa.
    let relativo = b.v().abs() * a.entrada() / a.v().abs() + a.v().abs().ln().abs() * b.entrada();
    let ruido = if relativo > 0.01 {
        f64::INFINITY
    } else {
        1.1 * relativo * y.aproximado()
    };
    // Um expoente minúsculo some ao lado de 1.
    let turvo = a.turvo || b.turvo || expoente.topo() < -180;
    let topo = y.topo() as f64;
    let y = if negativo { y.oposto() } else { y };
    aproximado(y, topo + relativa + 2.0, ruido, turvo)
}

// ------------------------------------------------------------ comparações

/// Lê um número do visor e diz quanto vale uma unidade da última casa mostrada.
fn ler_visor(texto: &str) -> (Real, f64) {
    let (mantissa, expoente) = texto.split_once('e').unwrap_or((texto, "0"));
    let decimais = mantissa
        .split_once(',')
        .map_or(0, |(_, d)| d.chars().count());
    let expoente = expoente.replace('−', "-").parse::<i32>().unwrap() - decimais as i32;
    let digitos: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let modulo = Racional::novo(digitos.parse().unwrap(), 1);
    let dez = Racional::novo(10, 1).potencia(expoente.unsigned_abs());
    let valor = modulo.vezes(&if expoente < 0 { dez.inverso() } else { dez });
    let valor = if texto.starts_with('−') {
        valor.oposto()
    } else {
        valor
    };
    (valor.real(), 10_f64.powi(expoente))
}

/// Lê o fim de um passo, que pode trazer o resto separado: `1 − 6,2e−16`.
fn ler_passo(texto: &str) -> (Real, f64) {
    for (sinal, soma) in [(" + ", true), (" − ", false)] {
        if let Some((a, b)) = texto.split_once(sinal) {
            let ((a, _), (b, unidade)) = (ler_visor(a), ler_visor(b));
            return (if soma { a.mais(&b) } else { a.menos(&b) }, unidade);
        }
    }
    ler_visor(texto)
}

fn calcular(texto: &str, ans: Option<f64>) -> Result<Saida, Erro> {
    Expressao.calcular(&Entrada {
        campos: vec![("ex".to_owned(), texto.to_owned())],
        ans,
        ..Entrada::default()
    })
}

fn visor_e_valor(texto: &str, ans: Option<f64>) -> Result<(String, Option<f64>), String> {
    match calcular(texto, ans)
        .map_err(|e| format!("“{e}”"))?
        .resultado
    {
        Resultado::Numero { texto, valor } => Ok((texto, valor)),
        outro => Err(format!("{outro:?}")),
    }
}

/// Confere uma expressão sorteada; devolve o que está errado. `Ok(false)` quer
/// dizer que o oráculo não alcança esta conta.
fn conferir(no: &No, texto: &str) -> Result<bool, String> {
    let obtido = resolver(texto, None);
    if resolver(&com_simbolos(texto), None) != obtido {
        return Err("muda quando se trocam os sinais do teclado".to_owned());
    }
    let esperado = match avaliar(no) {
        Err(Fim::Duvida) => return Ok(false),
        Err(Fim::Erro) => {
            return match obtido {
                Err(_) => Ok(true),
                Ok(c) => Err(format!("obtido {:e}, esperado erro", c.valor)),
            };
        }
        Ok(v) => v,
    };
    let certo = esperado.v();
    let conta = match obtido {
        Ok(conta) => conta,
        // Recusar é honesto só quando f64 perderia mesmo os algarismos.
        Err(e) if e.0.contains(RECUSA) && esperado.perdido() => return Ok(true),
        Err(e) => return Err(format!("obtido “{e}”, esperado {certo:e}")),
    };
    let saida = calcular(texto, None).map_err(|e| format!("o modo deu “{e}”"))?;
    let Resultado::Numero { texto: visor, .. } = &saida.resultado else {
        return Err("resultado que não é número".to_owned());
    };
    let fracao = saida.fatos.iter().find(|(nome, _)| nome == "Como fração");
    let fracao = fracao.map(|(_, valor)| valor.as_str());
    match &esperado.exato {
        Some(exato) => conferir_exata(exato, &conta, visor, fracao)?,
        None => conferir_com_funcao(&esperado, &conta, visor, fracao)?,
    }
    if let Some(passo) = saida.passos.last() {
        let (_, fim) = passo.conta.rsplit_once(" = ").ok_or("passo sem =")?;
        let (mostrado, unidade) = ler_passo(fim);
        let distancia = mostrado.menos(&Real::de_f64(conta.valor)).aproximado();
        // `valor` sai com 15 algarismos quando tem erro.
        if distancia.abs() > unidade + 5e-15 * certo.abs() {
            return Err(format!("último passo “{}”, visor {visor}", passo.conta));
        }
    }
    Ok(true)
}

/// Conta racional: nada de erro, em nenhum lugar.
fn conferir_exata(
    exato: &Racional,
    conta: &Conta,
    visor: &str,
    fracao: Option<&str>,
) -> Result<(), String> {
    let certos = exato.visor();
    if !certos.iter().any(|v| v == visor) {
        return Err(format!("visor {visor}, exato {}", certos.join(" ou ")));
    }
    let proximo = exato.f64_mais_proximo();
    if conta.valor != proximo || conta.erro != 0.0 {
        return Err(format!(
            "valor {:e} ± {:e}, o f64 mais próximo do exato é {proximo:e}",
            conta.valor, conta.erro
        ));
    }
    if let Some(fracao) = fracao
        && ler_fracao(fracao)? != *exato
    {
        return Err(format!("visor {visor} e fração errada, {fracao}"));
    }
    // Ans vale 15 algarismos: a um passo do empate, os dois arredondamentos
    // podem ir cada um para um lado, e ambos estão certos.
    let (repetido, _) = visor_e_valor("Ans", Some(conta.valor))?;
    if repetido != visor {
        let certo = exato.real();
        let unidade = 10_f64.powf(proximo.abs().log10().floor() - 9.0);
        let distancia = ler_visor(&repetido).0.menos(&certo).aproximado().abs();
        if distancia > 0.5 * unidade + 5e-15 * proximo.abs() {
            return Err(format!("visor {visor}, e Ans depois mostra {repetido}"));
        }
    }
    Ok(())
}

fn ler_fracao(fracao: &str) -> Result<Racional, String> {
    let (h, k) = fracao.split_once('/').ok_or("fração sem barra")?;
    let ler = |t: &str| t.parse::<i128>().map_err(|e| format!("{fracao}: {e}"));
    Ok(Racional::novo(
        ler(&h.replace('−', "-"))?,
        ler(k)?.unsigned_abs(),
    ))
}

fn conferir_com_funcao(
    esperado: &Valor,
    conta: &Conta,
    visor: &str,
    fracao: Option<&str>,
) -> Result<(), String> {
    let certo = esperado.v();
    let distancia = |r: &Real| r.menos(&esperado.real).aproximado().abs();
    if visor == "0" && !esperado.real.nulo() {
        return Err(format!("visor 0, certo {certo:e}"));
    }
    let do_valor = distancia(&Real::de_f64(conta.valor));
    // `valor` sai arredondado aos algarismos garantidos. A última casa vale menos
    // de 20 vezes o erro, e arredondar nela custa metade disso. O próprio
    // oráculo também erra: √(4) sai 2 a menos de 2⁻²⁰⁰.
    if do_valor > conta.erro * 11.0 + EPS * certo.abs() + esperado.incerteza.exp2() {
        return Err(format!(
            "valor {:e} ± {:e}, mas o certo, {certo:e}, está a {do_valor:e}",
            conta.valor, conta.erro
        ));
    }
    let (mostrado, unidade) = ler_visor(visor);
    // Com ruído pequeno o visor deve os dez algarismos; com ruído grande, só
    // não pode mostrar algarismo errado.
    let decima = 10_f64.powf(certo.abs().log10().floor() - 9.0);
    let tolerancia = if FOLGA * esperado.ruido < 0.1 * decima {
        0.5 * decima + FOLGA * esperado.ruido
    } else {
        unidade * (1.0 + 1e-9)
    };
    if distancia(&mostrado) > tolerancia {
        return Err(format!("visor {visor}, certo {certo:e}"));
    }
    if let Some(fracao) = fracao
        && distancia(&ler_fracao(fracao)?.real()) > 4.0 * esperado.ruido
    {
        return Err(format!("visor {visor} e fração {fracao}, certo {certo:e}"));
    }
    Ok(())
}

fn varrer(semente: u64, quantas: usize, so_racional: bool) {
    let mut s = Sorteio(semente);
    let (mut falhas, mut conferidas) = (Vec::new(), 0);
    for _ in 0..quantas {
        let nivel = 1 + s.ate(4) as u32;
        let no = sortear(&mut s, nivel, so_racional);
        let texto = escrever(&no, 1, &mut s);
        if texto.chars().count() > 1000 {
            continue;
        }
        match conferir(&no, &texto) {
            Ok(certa) => conferidas += usize::from(certa),
            Err(motivo) => falhas.push(format!("{texto}: {motivo}")),
        }
    }
    falhas.sort_by_key(|f| f.chars().count());
    assert!(
        falhas.is_empty(),
        "{} de {quantas} falharam; as menores:\n{}",
        falhas.len(),
        falhas[..falhas.len().min(12)].join("\n")
    );
    assert!(
        conferidas * 2 > quantas,
        "só {conferidas} de {quantas} conferidas"
    );
}

macro_rules! arvores {
    ($($nome:ident $semente:literal $racional:literal;)*) => {
        $(#[test]
        fn $nome() {
            varrer($semente, 6_000, $racional);
        })*
    };
}
arvores! {
    arvores_racionais_a 0x2545_F491_4F6C_DD1D true;
    arvores_racionais_b 0x9E37_79B9_7F4A_7C15 true;
    arvores_racionais_c 0x3C79_AC49_2BA7_B653 true;
    arvores_racionais_d 0x1CE4_E5B9_BF58_476D true;
    arvores_com_funcoes_a 0xD1B5_4A32_D192_ED03 false;
    arvores_com_funcoes_b 0x94D0_49BB_1331_11EB false;
    arvores_com_funcoes_c 0xA076_1D64_78BD_642F false;
    arvores_com_funcoes_d 0xE703_7ED1_A0B4_28DB false;
}

/// O oráculo contra valores publicados ou calculados fora daqui.
#[test]
fn oraculo_confere_com_valores_conhecidos() {
    let decimal = |t: &str| ler_visor(t).0;
    let real = |p, q| Racional::novo(p, q).real();
    for (nome, obtido, esperado_texto) in [
        // OEIS A001113, A002162 e A002193.
        ("e", real(1, 1).exp(), "2,718281828459045235360287471352662"),
        (
            "ln 2",
            real(2, 1).ln(),
            "0,693147180559945309417232121458176",
        ),
        (
            "√2",
            real(2, 1).raiz(),
            "1,414213562373095048801688724209698",
        ),
        // docs/pareceres/fase-1.md: série com 120 dígitos em Python e R.
        ("Φ(−12,3)", real(-123, 10).phi(), "4,52870695615882e−35"),
        ("Φ(−37,5)", real(-375, 10).phi(), "4,60535300958195e−308"),
        // A troca de fórmula fica em |x| = 4: as duas têm de concordar.
        ("Φ(−8)", real(-8, 1).phi(), "6,22096057427178e−16"),
        ("Φ(1,96)", real(196, 100).phi(), "0,97500210485178"),
        // Um argumento com a mantissa curta e outro com ela cheia.
        ("Φ(1)", real(1, 1).phi(), "0,841344746068543"),
        ("Φ(e⁰)", real(1, 1).exp().ln().phi(), "0,841344746068543"),
    ] {
        let esperado = decimal(esperado_texto);
        let erro = obtido.menos(&esperado).aproximado() / esperado.aproximado();
        let casas = esperado_texto.chars().filter(char::is_ascii_digit).count();
        let folga = if casas > 30 { 1e-30 } else { 1e-14 };
        assert!(erro.abs() < folga, "{nome}: {obtido:?}, erro {erro:e}");
    }
    let vizinhos = |x: i128| real(x, 1_000_000_000_000).phi();
    let salto = vizinhos(-4_000_000_000_001).menos(&vizinhos(-3_999_999_999_999));
    // φ(4)·2×10⁻¹² = 2,6766×10⁻¹⁶.
    assert!((salto.aproximado() / -2.676_604_5e-16 - 1.0).abs() < 1e-6);
    let sete = Racional::novo(1, 7);
    assert_eq!(sete.f64_mais_proximo(), 1.0 / 7.0);
    assert_eq!(sete.visor(), ["0,1428571429"]);
    assert_eq!(Racional::novo(-15, 10_u128.pow(21)).visor(), ["−1,5e−20"]);
}

/// Só + − × ÷ ^ inteiro ! C A CR: resultado exato, por maior que seja a parcela
/// que se cancela.
#[test]
fn racional_e_sempre_exata() {
    let mut falhas = Vec::new();
    for (texto, visor, valor) in [
        ("10^15+0,1−10^15", "0,1", 0.1),
        ("10^16+0,1−10^16", "0,1", 0.1),
        ("1000000,1−1000000", "0,1", 0.1),
        ("10^14+0,1002−10^14", "0,1002", 0.1002),
        ("7+6×10^−16−7", "6e−16", 6e-16),
        ("0,1+0,2−0,3", "0", 0.0),
        ("0,1+0,2", "0,3", 0.3),
        ("1÷3×3−1", "0", 0.0),
        ("100!−100!+1", "1", 1.0),
        ("170!−170!+1", "1", 1.0),
        ("100!+1−100!", "1", 1.0),
        ("100!÷98!", "9900", 9900.0),
        ("C(1000;500)−C(1000;500)+3", "3", 3.0),
        ("10^23−10^23+5", "5", 5.0),
        ("10^16+1−10^16", "1", 1.0),
        ("20!+1−20!", "1", 1.0),
        ("(10^16+1−10^16)×5+3", "8", 8.0),
        ("1÷(10^16+1−10^16)", "1", 1.0),
        ("1÷(100!+4−100!)", "0,25", 0.25),
        ("(10^20+7−10^20)!", "5040", 5040.0),
        ("(−2)^(10^20+3−10^20)", "−8", -8.0),
        ("3×10^16+2−3×10^16−1", "1", 1.0),
        ("1÷3×10^20−1÷3×10^20+7", "7", 7.0),
        ("1÷3−0,3333333333", "3,333333333e−11", 1.0 / 3e10),
    ] {
        match resolver(texto, None) {
            Err(e) => falhas.push(format!("{texto}: “{e}”, esperado {visor}")),
            Ok(conta) => {
                let (obtido, _) = visor_e_valor(texto, None).unwrap();
                if obtido != visor || conta.valor != valor || conta.erro != 0.0 {
                    falhas.push(format!(
                        "{texto}: visor {obtido}, valor {:e} ± {:e}; esperado {visor}",
                        conta.valor, conta.erro
                    ));
                }
            }
        }
    }
    // O divisor é zero de verdade.
    for texto in ["1÷(0,1+0,2−0,3)", "1÷(100!−100!)", "0^(10^20−1−10^20)"] {
        let obtido = resolver(texto, None);
        if !obtido.as_ref().is_err_and(|e| e.0.contains("por zero")) {
            falhas.push(format!("{texto}: {obtido:?}, esperado divisão por zero"));
        }
    }
    // Decidido: o valor intermediário tem de caber em f64.
    for texto in ["1000!÷998!", "1000!", "171!−171!"] {
        let obtido = resolver(texto, None).map(|c| c.valor);
        if obtido != Err(Erro("Resultado grande demais".to_owned())) {
            falhas.push(format!("{texto}: {obtido:?}, esperado erro de tamanho"));
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

/// A cauda da normal aparece em qualquer ordem em que se escreva.
#[test]
fn cauda_da_normal_em_todas_as_formas() {
    let mut falhas = Vec::new();
    let (oito, nove) = (phi_superior(8.0), phi_superior(9.0));
    for (texto, certo) in [
        ("1−Φ(8)", oito),
        ("(1−Φ(8))", oito),
        ("−Φ(8)+1", oito),
        ("0+1−Φ(8)", oito),
        ("1+0−Φ(8)", oito),
        ("1−(Φ(8))", oito),
        ("Φ(8)−1", -oito),
        ("Φ(9)−1", -nove),
        ("2×(1−Φ(8))", 2.0 * oito),
        ("2(1−Φ(8))", 2.0 * oito),
        ("1−Φ(4+4)", oito),
        ("1−Φ(−8)−1", -oito),
    ] {
        let certo = numero(certo, 10);
        let obtido = visor_e_valor(texto, None).map(|(visor, _)| visor);
        if obtido.as_ref() != Ok(&certo) {
            falhas.push(format!("{texto}: {obtido:?}, esperado {certo}"));
        }
    }
    // Aqui recusar também serve; mostrar 0, não.
    let certo = numero(oito - nove, 10);
    match visor_e_valor("Φ(9)−Φ(8)", None) {
        Ok((visor, _)) if visor != certo => {
            falhas.push(format!("Φ(9)−Φ(8): {visor}, esperado {certo}"));
        }
        Err(e) if !e.contains(RECUSA) => falhas.push(format!("Φ(9)−Φ(8): {e}")),
        _ => {}
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

#[test]
fn funcao_que_se_cancela() {
    let mut falhas = Vec::new();
    for (texto, certo) in [
        ("exp(40)−exp(40)+2", "2"),
        ("ln(e)−1", "0"),
        ("√(2)^2−2", "0"),
        ("π−π", "0"),
        ("exp(1)−e", "0"),
    ] {
        let obtido = visor_e_valor(texto, None).map(|(visor, _)| visor);
        if obtido.as_deref() != Ok(certo) {
            falhas.push(format!("{texto}: {obtido:?}, esperado {certo}"));
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

/// O último passo chega ao resultado: `π + 51517464,3 = 51517464,3 + 3,14…` só
/// troca a ordem das parcelas e deixa a soma por fazer.
#[test]
fn ultimo_passo_termina_a_conta() {
    let mut falhas = Vec::new();
    for texto in ["π+51517464,3", "10^6+e", "π−400000", "2+3×4", "1÷3+π"] {
        let saida = calcular(texto, None).unwrap();
        let conta = &saida.passos.last().unwrap().conta;
        let (_, fim) = conta.rsplit_once(" = ").unwrap();
        if fim.contains(" + ") || fim.contains(" − ") {
            falhas.push(format!("{texto}: “{conta}”"));
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

/// `(conta, conta com Ans, visor esperado)`: o Ans vale o que se viu.
fn conferir_ans(casos: &[(&str, &str, &str)]) {
    let mut falhas = Vec::new();
    for (conta, depois, certo) in casos {
        let (visto, valor) = match visor_e_valor(conta, None) {
            Ok(par) => par,
            Err(e) => {
                falhas.push(format!("{conta}: {e}"));
                continue;
            }
        };
        let repetido = visor_e_valor("Ans", valor).map(|(visor, _)| visor);
        if repetido.as_ref() != Ok(&visto) {
            falhas.push(format!("{conta}: visor {visto}, e Ans mostra {repetido:?}"));
        }
        let obtido = visor_e_valor(depois, valor).map(|(visor, _)| visor);
        if obtido.as_deref() != Ok(certo) {
            falhas.push(format!("{conta}, {depois}: {obtido:?}, esperado {certo}"));
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

#[test]
fn ans_de_conta_racional() {
    conferir_ans(&[
        ("0,1", "Ans×10", "1"),
        ("1000000,1−1000000", "Ans×10", "1"),
        ("10^15+0,1−10^15", "Ans×10", "1"),
        ("1÷3", "Ans×3", "1"),
        ("0,1+0,2", "Ans−0,3", "0"),
        ("2÷3", "Ans+1÷3", "1"),
        ("0,07", "(Ans×100)!", "5040"),
        ("1÷3−0,3333333333", "Ans×3", "1e−10"),
        ("20!", "Ans÷19!", "20"),
        ("100!−100!+1", "Ans+1", "2"),
    ]);
}

/// Aqui o visor mostra menos de dez algarismos, e o f64 guardado tem mais:
/// quem guarda precisa levar o erro junto ou arredondar.
#[test]
fn ans_de_conta_com_poucos_algarismos() {
    conferir_ans(&[
        ("√(2)", "Ans^2", "2"),
        ("π×10^10−31415926535", "Ans×0", "0"),
        ("exp(20)−485165195", "Ans×0", "0"),
    ]);
}

// ----------------------------------------------------------- texto hostil

/// Nenhum texto da saída mostra valor não finito nem nome do Rust.
fn limpo(texto: &str) -> bool {
    let mut dentro = false;
    let fora: String = texto
        .chars()
        .filter(|&c| {
            dentro = c == '“' || (dentro && c != '”');
            !dentro
        })
        .collect();
    !fora.split(|c: char| !c.is_alphanumeric()).any(|p| {
        [
            "NaN",
            "nan",
            "inf",
            "indefinido",
            "None",
            "Err",
            "f64",
            "panic",
        ]
        .contains(&p)
    })
}

fn conferir_hostil(texto: &str, ans: Option<f64>) -> bool {
    match calcular(texto, ans) {
        Ok(saida) => {
            let Resultado::Numero {
                texto: visor,
                valor,
            } = &saida.resultado
            else {
                panic!("{texto:?}: {:?}", saida.resultado);
            };
            if let Some(valor) = valor {
                assert!(valor.is_finite(), "{texto:?}: {valor}");
                assert!(
                    *valor != 0.0 || valor.is_sign_positive(),
                    "{texto:?} deu −0"
                );
            } else {
                // Só falta valor abaixo do menor f64 normal, 2,2e−308.
                let expoente = visor.split_once("e−").map(|(_, e)| e.parse::<u32>());
                assert!(
                    matches!(expoente, Some(Ok(308..))),
                    "{texto:?} sem valor, visor {visor}"
                );
            }
            let mut textos = vec![visor, &saida.linha];
            textos.extend(saida.passos.iter().flat_map(|p| [&p.titulo, &p.conta]));
            textos.extend(saida.fatos.iter().flat_map(|(a, b)| [a, b]));
            for t in textos {
                assert!(!t.is_empty() && limpo(t), "{texto:?}: {t:?}");
            }
            true
        }
        Err(Erro(m)) => {
            assert!(m.chars().count() > 10 && limpo(&m), "{texto:?}: {m:?}");
            false
        }
    }
}

const PEDACOS: [&str; 44] = [
    "1",
    "2,5",
    "0",
    ",",
    "1000",
    "170",
    "999999999999999999999",
    "+",
    "−",
    "-",
    "×",
    "÷",
    "^",
    "^",
    "!",
    "(",
    ")",
    ")",
    ";",
    "π",
    "e",
    "Ans",
    "√(",
    "ln(",
    "exp(",
    "Φ(",
    "C(",
    "A(",
    "CR(",
    "×10^",
    "×10^−308",
    "×10^308",
    "1÷3",
    "1−Φ(",
    " ",
    "\t",
    "é",
    "\u{0}",
    "👩‍🔬",
    "٣",
    "\u{202e}",
    ".",
    "inf",
    "NaN",
];

fn lixo(semente: u64) {
    let mut s = Sorteio(semente);
    let mut validos = 0;
    for _ in 0..12_000 {
        let quantos = 1 + s.ate(14);
        // Metade só com os pedaços da gramática, para chegar até a conta.
        let limite = if s.ate(2) == 0 { 34 } else { PEDACOS.len() };
        let texto: String = (0..quantos).map(|_| PEDACOS[s.ate(limite)]).collect();
        let ans = s.escolha(&[
            None,
            Some(2.0),
            Some(-0.0),
            Some(f64::MAX),
            Some(5e-324),
            Some(-1e-300),
            Some(f64::NAN),
            Some(f64::NEG_INFINITY),
        ]);
        validos += usize::from(conferir_hostil(&texto, ans));
    }
    assert!(validos > 200, "só {validos} textos válidos");
}

#[test]
fn lixo_da_gramatica_a() {
    lixo(0xBF58_476D_1CE4_E5B9);
}

#[test]
fn lixo_da_gramatica_b() {
    lixo(0x2127_599B_F432_5C37);
}

/// Caracteres sorteados de todo o Unicode, em textos curtos e no limite de 1000.
#[test]
fn unicode_ao_acaso() {
    let mut s = Sorteio(0x5851_F42D_4C95_7F2D);
    for i in 0..3000 {
        let tamanho = if i % 50 == 0 {
            990 + s.ate(20)
        } else {
            1 + s.ate(12)
        };
        let texto: String = (0..tamanho)
            .filter_map(|_| {
                let limite = s.escolha(&[0x80, 0x800, 0x3000, 0x11_0000]);
                char::from_u32(s.ate(limite) as u32)
            })
            .collect();
        conferir_hostil(&texto, Some(1.0));
    }
}

/// Todo caractere que existe, sozinho e no meio de uma conta.
fn cada_caractere(resto: u32) {
    for c in (resto..0x11_0000).step_by(8).filter_map(char::from_u32) {
        for texto in [format!("{c}"), format!("1{c}1")] {
            match resolver(&texto, None) {
                Ok(conta) => assert!(conta.valor.is_finite(), "{texto:?}"),
                Err(e) => assert!(!e.0.is_empty() && limpo(&e.0), "{texto:?}: {e}"),
            }
        }
    }
}

macro_rules! caracteres {
    ($($nome:ident $resto:expr;)*) => {
        $(#[test]
        fn $nome() {
            cada_caractere($resto);
        })*
    };
}
caracteres! {
    cada_caractere_0 0;
    cada_caractere_1 1;
    cada_caractere_2 2;
    cada_caractere_3 3;
    cada_caractere_4 4;
    cada_caractere_5 5;
    cada_caractere_6 6;
    cada_caractere_7 7;
}

#[test]
fn milhares_de_repeticoes() {
    for n in [99, 100, 101, 499, 500, 998, 999, 1000, 1001, 5_000, 100_000] {
        for (antes, meio, depois) in [
            ("(", "1", ""),
            ("(", "1", ")"),
            ("−", "1", ""),
            ("+-", "1", ""),
            ("2^", "1", ""),
            ("0^", "0", ""),
            ("", "0", "!"),
            ("", "3", "!"),
            ("", "1", "^"),
            ("exp(", "0", ""),
            ("C(", "1", ";1)"),
            ("", "1", "÷3"),
            ("", "", "π"),
            ("", "", "9"),
            ("", "0,", "0"),
            ("", "", " "),
            ("", "", "\u{301}"),
        ] {
            let texto = format!("{}{meio}{}", antes.repeat(n), depois.repeat(n));
            let deu = conferir_hostil(&texto, None);
            assert!(
                !deu || texto.chars().count() <= 1000,
                "{antes}{meio}{depois} × {n}"
            );
        }
    }
}

#[test]
fn precedencia_e_sintaxe() {
    let pi = std::f64::consts::PI;
    for (texto, esperado) in [
        ("−2^2", -4.0),
        ("2^−1", 0.5),
        ("2^3^2", 512.0),
        ("−2^−2", -0.25),
        ("2^−3^2", 1.0 / 512.0),
        ("−3!^2", -36.0),
        ("2^3!", 64.0),
        ("3!!", 720.0),
        ("3!2", 12.0),
        ("2(3+1)", 8.0),
        ("1÷2π", 0.5 * pi),
        ("8÷2(2+2)", 16.0),
        ("−2(3)^2", -18.0),
        ("2--2", 4.0),
        ("2-−-2", 0.0),
        ("10−2−3", 5.0),
        ("64÷4÷2", 8.0),
        ("12÷3×2", 8.0),
        (",5+5,", 5.5),
        ("C(4;2", 6.0),
        ("√((1+3)×4", 4.0),
        ("0^0", 1.0),
        ("0!", 1.0),
        ("(−1)^1001", -1.0),
        ("Ans^2", 9.0),
        ("−Ans^2", -9.0),
        ("2Ans", -6.0),
        ("0,07×100!", 0.07 * 9.332_621_544_394_41e157),
    ] {
        let obtido = resolver(texto, Some(-3.0)).map(|c| c.valor);
        let perto = obtido
            .as_ref()
            .is_ok_and(|v| (v - esperado).abs() <= 1e-14 * esperado.abs());
        assert!(perto, "{texto}: obtido {obtido:?}, esperado {esperado}");
    }
    for texto in [
        "1)", "(1))", "C(4;2))", "1 2", "1,2,3", "2×", "×2", "()", "C()", "C(1)", "√()", "1+;",
        "Ans Ans)", "5÷0", "0÷0",
    ] {
        assert!(resolver(texto, Some(-3.0)).is_err(), "{texto}");
    }
}

/// Um expoente que só não é inteiro pelo arredondamento é inteiro.
#[test]
fn expoente_inteiro_a_menos_do_arredondamento() {
    for (texto, esperado) in [
        ("(−2)^(0,07×100)", -128.0),
        ("(−8)^(0,3÷0,1)", -512.0),
        ("(0,07×100)!", 5040.0),
        ("C(0,07×100;0,3÷0,1)", 35.0),
    ] {
        assert_eq!(
            resolver(texto, None).map(|c| c.valor),
            Ok(esperado),
            "{texto}"
        );
    }
}

/// Colado de outro programa: tabulação e quebra de linha separam, mas a linha
/// do visor é uma só.
#[test]
fn linha_do_visor_sem_quebra() {
    for texto in ["1\t+\t2", "1\n+2", "\r\n1+2\r\n", "1\u{2028}+2"] {
        let saida = calcular(texto, None).unwrap();
        assert!(
            !saida
                .linha
                .contains(|c: char| c.is_control() || c == '\u{2028}'),
            "{texto:?} → linha {:?}",
            saida.linha
        );
    }
}

/// Caractere que não se vê precisa ser anunciado como tal: “O símbolo “” não é
/// usado aqui” não diz o que apagar.
#[test]
fn caractere_invisivel_tem_mensagem_propria() {
    let mut falhas = Vec::new();
    for c in [
        '\u{0}', '\u{7f}', '\u{ad}', '\u{200b}', '\u{200e}', '\u{202e}', '\u{2060}', '\u{feff}',
    ] {
        let mensagem = resolver(&format!("1{c}+2"), None).unwrap_err().0;
        if !mensagem.contains("invisível") {
            falhas.push(format!("U+{:04X}: {}", c as u32, mensagem.escape_debug()));
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

/// O fato “Como fração” é a fração exata ou não aparece, mesmo quando o valor
/// calculado em f64 seria só ruído depois do primeiro algarismo.
#[test]
fn fracao_nao_sai_do_ruido() {
    let mut falhas = Vec::new();
    for (texto, exata) in [
        ("10^15+0,1−10^15", "1/10"),
        ("10^12+0,8−10^12", "4/5"),
        ("100000000000+0,03−100000000000", "3/100"),
        ("10^12−1−10^12+0,001^4", "inteiro"),
        ("3000000,5−3000000", "1/2"),
    ] {
        let saida = calcular(texto, None).unwrap();
        for (nome, fracao) in &saida.fatos {
            if nome == "Como fração" && fracao != exata {
                falhas.push(format!("{texto}: {fracao}, exata {exata}"));
            }
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

/// Perto do fim da faixa do `f64`: ou os algarismos estão certos, ou a conta é
/// recusada. Nunca um 0, que Ans levaria adiante como zero exato.
#[test]
fn funcao_minuscula_nunca_vira_zero() {
    let mut recusadas = 0;
    for decimo in 6900..7600 {
        let x = f64::from(decimo) / 10.0;
        let escrito = format!("{x:.1}").replace('.', ",");
        // exp(−x) = 10^(−x·log₁₀e): a mantissa sai da parte fracionária.
        let log = -x * std::f64::consts::LOG10_E;
        let (expoente, mantissa) = (log.floor(), 10_f64.powf(log - log.floor()));
        for texto in [format!("exp(−{escrito})"), format!("exp(−{escrito}÷2)^2")] {
            match calcular(&texto, None) {
                Err(e) => {
                    assert!(expoente < -300.0, "{texto}: {e}");
                    recusadas += 1;
                }
                Ok(saida) => {
                    let Resultado::Numero {
                        texto: visor,
                        valor,
                    } = saida.resultado
                    else {
                        panic!("{texto}");
                    };
                    let (m, e) = visor
                        .split_once("e−")
                        .unwrap_or_else(|| panic!("{texto} = {visor}"));
                    let casas = m.split_once(',').map_or(0, |(_, d)| d.len());
                    let m: f64 = m.replace(',', ".").parse().unwrap();
                    let e: f64 = e.parse().unwrap();
                    let mostrado = m * 10_f64.powf(-e - expoente);
                    let unidade = 10_f64.powf(-(casas as f64) - e - expoente);
                    assert!(
                        (mostrado - mantissa).abs() <= unidade * 1.001,
                        "{texto} = {visor}, certo {mantissa}e{expoente}"
                    );
                    assert_ne!(valor, Some(0.0), "{texto}");
                }
            }
        }
    }
    assert!(recusadas > 0);
    for texto in [
        "exp(−800)",
        "Φ(−39)",
        "exp(−700)×exp(−100)",
        "Φ(40)−1",
        "2^−1100,5",
        "−Φ(−50)",
        "exp(−1000)!",
        "1÷exp(−1000)",
    ] {
        assert!(calcular(texto, None).is_err(), "{texto}");
    }
    for (texto, certo) in [
        ("exp(−1000)+1", 1.0),
        ("Φ(40)", 1.0),
        ("Φ(−40)+2", 2.0),
        ("(e+4−e)!", 24.0),
    ] {
        assert_eq!(resolver(texto, None).unwrap().valor, certo, "{texto}");
    }
}
