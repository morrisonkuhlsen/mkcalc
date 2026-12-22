//! Expressão livre: texto em árvore, árvore em número.
//!
//! Precedência, da mais forte para a mais fraca: `!`; `^`, à direita; sinal;
//! `× ÷` e o produto implícito, da esquerda para a direita; `+ −`.
//!
//! A árvore é uma lista de nós em que cada nó só aponta para nós anteriores.
//! Por isso calcular e destruir são laços simples, sem recursão, e a ordem da
//! lista já é a ordem em que as contas são feitas.

mod medida;
mod passos;
mod racional;
mod valor;

use crate::combinatoria;
use crate::formato::{Decimal, algarismos_certos, unidade_garantida};
use crate::idioma::{frase, ingles, marca_decimal};
use crate::modo::{Erro, Passo};
use medida::Medida;
use passos::Escrito;
use racional::Racional;
use std::collections::HashMap;
#[cfg(test)]
use valor::{PEQUENO_DEMAIS, SEM_ALGARISMOS};
use valor::{Valor, pequeno_demais, sem_algarismos};

const MAIOR_TEXTO: usize = 1000;
/// Parênteses e potências um dentro do outro. Cada nível gasta alguns quadros
/// de pilha na leitura.
const MAIOR_NIVEL: usize = 100;
/// Um valor com erro guarda no máximo estes algarismos em Ans: é o que um `f64`
/// devolve sem mudar nenhum.
const ALGARISMOS_GUARDADOS: usize = 15;
/// Muito além do que cabe em `f64` com os 1000 algarismos de um texto.
const MAIOR_POTENCIA_DE_DEZ: i32 = 3000;
/// Limites de “Como fração”.
const MAIOR_DENOMINADOR: u64 = 100_000;
const MAIOR_NUMERADOR: u64 = 1_000_000_000_000_000;

fn erro<T>(mensagem: impl Into<String>) -> Result<T, Erro> {
    Err(Erro(mensagem.into()))
}

/// Resultado de uma expressão e as contas feitas, em ordem.
#[derive(Debug, Clone, PartialEq)]
pub struct Conta {
    /// O `f64` mais próximo do resultado exato, ou o resultado com erro
    /// arredondado aos algarismos garantidos: Ans repete o que o visor mostra.
    pub valor: f64,
    /// Maior erro absoluto do cálculo que deu `valor`. Zero quando a conta foi
    /// feita com frações exatas, do começo ao fim.
    pub erro: f64,
    pub passos: Vec<Passo>,
    visto: Visto,
}

/// De onde sai o texto do visor.
#[derive(Debug, Clone, PartialEq)]
enum Visto {
    Exato(Racional),
    /// Só os algarismos garantidos, e quantos são.
    Garantido(Decimal, usize),
    /// O erro só alcança o fim do `f64`.
    Direto(f64),
}

impl Conta {
    fn nova(resultado: &Valor, passos: Vec<Passo>) -> Result<Self, Erro> {
        let Medida { valor, erro: folga } = resultado.total();
        let (valor, erro, visto) = if let Some(fracao) = resultado.fracao() {
            (valor, 0.0, Visto::Exato(fracao.clone()))
        } else {
            match algarismos_certos(valor, folga) {
                Some(certos) if certos > ALGARISMOS_GUARDADOS => {
                    (valor, folga, Visto::Direto(valor))
                }
                Some(certos) => {
                    let decimal = if certos == 0 {
                        Decimal::de_f64(unidade_garantida(valor, folga), 1)
                    } else {
                        Decimal::de_f64(valor, certos)
                    };
                    let redondo = decimal.valor();
                    let erro = (folga + (valor - redondo).abs()) * (1.0 + 4.0 * f64::EPSILON);
                    (redondo, erro, Visto::Garantido(decimal, certos.max(1)))
                }
                // O fim da faixa do f64, como em exp(−1000), e não cancelamento.
                // Mostrar 0 passaria um zero falso adiante, por Ans e MS.
                None if folga <= f64::MIN_POSITIVE => return erro(pequeno_demais()),
                None => return erro(sem_algarismos()),
            }
        };
        Ok(Self {
            // Somar zero tira o sinal de −0.
            valor: valor + 0.0,
            erro,
            passos,
            visto,
        })
    }

    /// Arredondado para o visor, e com quantos algarismos ele se escreve.
    fn decimal(&self, algarismos: usize) -> (Decimal, usize) {
        match &self.visto {
            Visto::Exato(fracao) => (fracao.decimal(algarismos).0, algarismos),
            Visto::Garantido(decimal, certos) => {
                (decimal.arredondado(algarismos), algarismos.min(*certos))
            }
            Visto::Direto(valor) => (Decimal::de_f64(*valor, algarismos), algarismos),
        }
    }

    /// O valor só com os algarismos garantidos, até `algarismos`.
    #[must_use]
    pub fn texto(&self, algarismos: usize) -> String {
        let (decimal, largura) = self.decimal(algarismos);
        decimal.escrever(largura)
    }

    /// O mesmo que o visor mostra, vezes 100. `None` quando não cabe em `f64`.
    #[must_use]
    pub fn porcentagem(&self, algarismos: usize) -> Option<String> {
        if !(self.valor * 100.0).is_finite() {
            return None;
        }
        let (mut decimal, largura) = self.decimal(algarismos);
        if !decimal.digitos.is_empty() {
            decimal.expoente += 2;
        }
        Some(format!("{}%", decimal.escrever(largura)))
    }

    /// Fração irredutível do resultado exato, se não for inteiro nem longa demais.
    #[must_use]
    pub fn fracao(&self) -> Option<String> {
        let Visto::Exato(fracao) = &self.visto else {
            return None;
        };
        let (h, k) = fracao.partes();
        let cabe = h.para_u64()? < MAIOR_NUMERADOR && k.para_u64()? <= MAIOR_DENOMINADOR;
        let sinal = if fracao.negativo() { "−" } else { "" };
        (cabe && !fracao.e_inteiro()).then(|| format!("{sinal}{h}/{k}"))
    }
}

/// Lê e calcula. `ans` é o último resultado guardado, se houver.
///
/// # Errors
/// Texto que não forma uma expressão, conta impossível ou resultado que não
/// cabe em `f64`.
pub fn resolver(texto: &str, ans: Option<f64>) -> Result<Conta, Erro> {
    ler(texto)?.calcular(ans)
}

/// Troca o que se digita no teclado pelos símbolos da calculadora.
#[must_use]
pub fn com_simbolos(texto: &str) -> String {
    nomes_em_simbolos(texto)
        .replace('-', "−")
        .replace('*', "×")
        .replace('/', "÷")
        .replace('P', "A")
}

/// Os nomes por extenso do que não existe no teclado. Nenhuma outra palavra da
/// expressão contém um deles.
#[must_use]
pub fn nomes_em_simbolos(texto: &str) -> String {
    texto
        .replace("sqrt", "√")
        .replace("phi", "Φ")
        .replace("pi", "π")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Constante {
    Pi,
    E,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Funcao {
    Raiz,
    Ln,
    Exp,
    Phi,
}

impl Funcao {
    fn nome(self) -> &'static str {
        match self {
            Self::Raiz => "√",
            Self::Ln => "ln",
            Self::Exp => "exp",
            Self::Phi => "Φ",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Contagem {
    Combinacao,
    Arranjo,
    ComRepeticao,
}

impl Contagem {
    fn nome(self) -> &'static str {
        match self {
            Self::Combinacao => "C",
            Self::Arranjo => "A",
            Self::ComRepeticao => "CR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Operacao {
    Soma,
    Subtracao,
    Produto,
    Divisao,
    Potencia,
}

// ---------------------------------------------------------------- léxico

#[derive(Debug, Clone, PartialEq)]
enum Simbolo {
    /// O texto já vem com ponto decimal, pronto para o `parse` do Rust.
    Numero(String),
    Constante(Constante),
    Ans,
    Funcao(Funcao),
    Contagem(Contagem),
    Mais,
    Menos,
    Vezes,
    Dividido,
    Elevado,
    Exclamacao,
    Abre,
    Fecha,
    Separador,
}

/// Do mais longo para o mais curto quando um começa pelo outro.
const PALAVRAS: [(&str, Simbolo); 26] = [
    ("Ans", Simbolo::Ans),
    ("exp", Simbolo::Funcao(Funcao::Exp)),
    ("ln", Simbolo::Funcao(Funcao::Ln)),
    ("CR", Simbolo::Contagem(Contagem::ComRepeticao)),
    ("C", Simbolo::Contagem(Contagem::Combinacao)),
    ("A", Simbolo::Contagem(Contagem::Arranjo)),
    // O nome mais comum do arranjo em inglês.
    ("P", Simbolo::Contagem(Contagem::Arranjo)),
    ("√", Simbolo::Funcao(Funcao::Raiz)),
    ("sqrt", Simbolo::Funcao(Funcao::Raiz)),
    ("Φ", Simbolo::Funcao(Funcao::Phi)),
    ("phi", Simbolo::Funcao(Funcao::Phi)),
    ("π", Simbolo::Constante(Constante::Pi)),
    ("pi", Simbolo::Constante(Constante::Pi)),
    ("e", Simbolo::Constante(Constante::E)),
    ("+", Simbolo::Mais),
    ("−", Simbolo::Menos),
    ("-", Simbolo::Menos),
    ("×", Simbolo::Vezes),
    ("*", Simbolo::Vezes),
    ("÷", Simbolo::Dividido),
    ("/", Simbolo::Dividido),
    ("^", Simbolo::Elevado),
    ("!", Simbolo::Exclamacao),
    ("(", Simbolo::Abre),
    (")", Simbolo::Fecha),
    (";", Simbolo::Separador),
];

fn separar(texto: &str) -> Result<Vec<Simbolo>, Erro> {
    let mut simbolos = Vec::new();
    let mut resto = texto.trim_start();
    while let Some(c) = resto.chars().next() {
        let tamanho = if c == ',' && ingles() {
            // A vírgula separa valores; em português ela é a marca decimal.
            simbolos.push(Simbolo::Separador);
            1
        } else if c.is_ascii_digit() || c == marca_decimal() {
            let (literal, tamanho) = ler_literal(resto)?;
            simbolos.push(Simbolo::Numero(literal));
            tamanho
        } else if let Some((palavra, simbolo)) = PALAVRAS.iter().find(|(p, _)| resto.starts_with(p))
        {
            simbolos.push(simbolo.clone());
            palavra.len()
        } else {
            return erro(desconhecido(c, texto, texto.len() - resto.len()));
        };
        resto = resto[tamanho..].trim_start();
    }
    Ok(simbolos)
}

/// Número no começo do texto e quantos bytes ele ocupa.
fn ler_literal(texto: &str) -> Result<(String, usize), Erro> {
    let marca = marca_decimal();
    let mut virgula = false;
    let fim = texto
        .find(|c: char| {
            !(c.is_ascii_digit() || (c == marca && !std::mem::replace(&mut virgula, true)))
        })
        .unwrap_or(texto.len());
    if texto[fim..].starts_with(marca) {
        return erro(frase(
            "Há duas vírgulas no mesmo número: para separar valores, use ;",
            "There are two decimal points in the same number: remove one",
        ));
    }
    let literal = &texto[..fim];
    if literal == marca.to_string() {
        return erro(frase(
            "Há uma vírgula sem número: escreva como 0,5",
            "There is a decimal point with no number: write it as 0.5",
        ));
    }
    Ok((literal.replace(marca, "."), fim))
}

/// Controles e os caracteres sem desenho do Unicode (`Default_Ignorable` e as
/// marcas de anotação), que chegam em texto colado.
fn invisivel(c: char) -> bool {
    c.is_control()
        || matches!(c,
            '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}'
            | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}'
            | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
}

/// `posicao` é onde `c` está no texto.
fn desconhecido(c: char, texto: &str, posicao: usize) -> String {
    if c == '.' {
        return "Use vírgula nas casas decimais e não separe os milhares".to_owned();
    }
    if invisivel(c) {
        return frase(
            "Há um caractere invisível na expressão: apague e digite de novo",
            "There is an invisible character in the expression: delete it and type again",
        )
        .to_owned();
    }
    if c.is_alphabetic() {
        // A palavra inteira: em “Phi(1)” o P é lido como arranjo, e o erro só
        // aparece no h.
        let inicio = texto[..posicao]
            .char_indices()
            .rev()
            .take_while(|(_, c)| c.is_alphabetic())
            .last()
            .map_or(posicao, |(i, _)| i);
        let palavra: String = texto[inicio..]
            .chars()
            .take_while(|c| c.is_alphabetic())
            .take(20)
            .collect();
        return frase(
            format!(
                "“{palavra}” não existe aqui: use √ (sqrt), ln, exp, Φ (phi), C, A, CR, π (pi), e ou Ans"
            ),
            format!(
                "“{palavra}” does not exist here: use √ (sqrt), ln, exp, Φ (phi), C, A or P, CR, π (pi), e or Ans"
            ),
        );
    }
    frase(
        format!("O símbolo “{c}” não é usado aqui: troque ou apague"),
        format!("The symbol “{c}” is not used here: replace or delete it"),
    )
}

// ---------------------------------------------------------------- árvore

/// Posição de um nó já criado.
type Indice = usize;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum No {
    Numero(Racional),
    /// `1,5×10^−7`, lido como um número só. Ver [`Leitor::cientifico`].
    Cientifico {
        valor: Racional,
        texto: String,
    },
    Constante(Constante),
    Ans,
    Oposto(Indice),
    Fatorial(Indice),
    Binaria(Operacao, Indice, Indice),
    Funcao(Funcao, Indice),
    Contagem(Contagem, Indice, Indice),
}

/// Expressão lida. O último nó é a raiz. Partes escritas iguais são o mesmo nó:
/// a conta é feita uma vez, e a diferença entre elas é zero de verdade. A raiz
/// contém todas as outras partes, e por isso nunca repete uma delas.
struct Arvore {
    nos: Vec<No>,
}

fn ler(texto: &str) -> Result<Arvore, Erro> {
    if texto.chars().nth(MAIOR_TEXTO).is_some() {
        return erro(frase(
            format!("A expressão passou de {MAIOR_TEXTO} caracteres: divida a conta em partes"),
            format!("The expression is longer than {MAIOR_TEXTO} characters: split it into parts"),
        ));
    }
    let simbolos = separar(texto)?;
    if simbolos.is_empty() {
        return erro(frase("Digite uma expressão", "Type an expression"));
    }
    let mut leitor = Leitor {
        simbolos,
        posicao: 0,
        nos: Vec::new(),
        criados: HashMap::new(),
        nivel: 0,
    };
    leitor.soma()?;
    if leitor.posicao < leitor.simbolos.len() {
        return leitor.fora_do_lugar();
    }
    Ok(Arvore { nos: leitor.nos })
}

struct Leitor {
    simbolos: Vec<Simbolo>,
    posicao: usize,
    nos: Vec<No>,
    criados: HashMap<No, Indice>,
    nivel: usize,
}

impl Leitor {
    fn atual(&self) -> Option<&Simbolo> {
        self.simbolos.get(self.posicao)
    }

    /// Avança se o próximo símbolo for este.
    fn consumir(&mut self, simbolo: &Simbolo) -> bool {
        let achou = self.atual() == Some(simbolo);
        self.posicao += usize::from(achou);
        achou
    }

    fn criar(&mut self, no: No) -> Indice {
        *self.criados.entry(no).or_insert_with_key(|no| {
            self.nos.push(no.clone());
            self.nos.len() - 1
        })
    }

    fn entrar(&mut self) -> Result<(), Erro> {
        self.nivel += 1;
        if self.nivel > MAIOR_NIVEL {
            return erro(frase(
                format!(
                    "Há mais de {MAIOR_NIVEL} parênteses ou potências um dentro do outro: divida a conta em partes"
                ),
                format!(
                    "More than {MAIOR_NIVEL} parentheses or powers inside one another: split the calculation into parts"
                ),
            ));
        }
        Ok(())
    }

    fn sair(&mut self) {
        self.nivel -= 1;
    }

    fn soma(&mut self) -> Result<Indice, Erro> {
        let mut esquerda = self.produto()?;
        loop {
            let operacao = match self.atual() {
                Some(Simbolo::Mais) => Operacao::Soma,
                Some(Simbolo::Menos) => Operacao::Subtracao,
                _ => return Ok(esquerda),
            };
            self.posicao += 1;
            let direita = self.produto()?;
            esquerda = self.criar(No::Binaria(operacao, esquerda, direita));
        }
    }

    fn produto(&mut self) -> Result<Indice, Erro> {
        let mut esquerda = self.com_sinal()?;
        loop {
            let (operacao, direita) = match self.atual() {
                Some(Simbolo::Vezes) => {
                    self.posicao += 1;
                    (Operacao::Produto, self.com_sinal()?)
                }
                Some(Simbolo::Dividido) => {
                    self.posicao += 1;
                    (Operacao::Divisao, self.com_sinal()?)
                }
                // Produto implícito. Dois números seguidos não são produto.
                Some(Simbolo::Numero(_)) => match self.simbolos.get(self.posicao - 1) {
                    Some(Simbolo::Numero(_)) => return Ok(esquerda),
                    // Quem escreve 1,5e3 costuma querer 1500, e não 1,5·e·3.
                    Some(Simbolo::Constante(Constante::E)) => {
                        return erro(frase(
                            "Para potência de dez, escreva ×10^; para multiplicar por e, escreva ×",
                            "For a power of ten, write ×10^; to multiply by e, write ×",
                        ));
                    }
                    _ => (Operacao::Produto, self.potencia()?),
                },
                Some(
                    Simbolo::Constante(_)
                    | Simbolo::Ans
                    | Simbolo::Funcao(_)
                    | Simbolo::Contagem(_)
                    | Simbolo::Abre,
                ) => (Operacao::Produto, self.potencia()?),
                _ => return Ok(esquerda),
            };
            esquerda = self.criar(No::Binaria(operacao, esquerda, direita));
        }
    }

    fn com_sinal(&mut self) -> Result<Indice, Erro> {
        let mut negativo = false;
        loop {
            if self.consumir(&Simbolo::Menos) {
                negativo = !negativo;
            } else if !self.consumir(&Simbolo::Mais) {
                break;
            }
        }
        let valor = self.potencia()?;
        Ok(if negativo {
            self.criar(No::Oposto(valor))
        } else {
            valor
        })
    }

    fn potencia(&mut self) -> Result<Indice, Erro> {
        let base = self.com_fatorial()?;
        if !self.consumir(&Simbolo::Elevado) {
            return Ok(base);
        }
        self.entrar()?;
        let expoente = self.com_sinal()?;
        self.sair();
        Ok(self.criar(No::Binaria(Operacao::Potencia, base, expoente)))
    }

    fn com_fatorial(&mut self) -> Result<Indice, Erro> {
        let mut valor = self.elemento()?;
        while self.consumir(&Simbolo::Exclamacao) {
            valor = self.criar(No::Fatorial(valor));
        }
        Ok(valor)
    }

    fn elemento(&mut self) -> Result<Indice, Erro> {
        let Some(simbolo) = self.atual().cloned() else {
            return erro(frase(
                "A expressão está incompleta: falta um número no fim",
                "The expression is incomplete: a number is missing at the end",
            ));
        };
        let no = match simbolo {
            Simbolo::Numero(literal) => {
                if let Some(no) = self.cientifico(&literal)? {
                    no
                } else {
                    self.posicao += 1;
                    No::Numero(ler_decimal(&literal, 0)?)
                }
            }
            Simbolo::Constante(c) => {
                self.posicao += 1;
                No::Constante(c)
            }
            Simbolo::Ans => {
                self.posicao += 1;
                No::Ans
            }
            Simbolo::Abre => {
                let dentro = self.argumentos("")?;
                return match dentro[..] {
                    [unico] => Ok(unico),
                    _ => erro(frase(
                        "O ; só separa os valores de C, A e CR",
                        "The , only separates the values of C, A and CR",
                    )),
                };
            }
            Simbolo::Funcao(f) => {
                self.posicao += 1;
                match self.argumentos(f.nome())?[..] {
                    [x] => No::Funcao(f, x),
                    _ => {
                        return erro(frase(
                            format!("{} pede um valor só", f.nome()),
                            format!("{} takes a single value", f.nome()),
                        ));
                    }
                }
            }
            Simbolo::Contagem(c) => {
                self.posicao += 1;
                let nome = c.nome();
                match self.argumentos(nome)?[..] {
                    [n, k] => No::Contagem(c, n, k),
                    _ => {
                        return erro(frase(
                            format!("{nome} pede dois valores separados por ;, como {nome}(5;2)"),
                            format!(
                                "{nome} takes two values separated by a comma, like {nome}(5,2)"
                            ),
                        ));
                    }
                }
            }
            _ => return self.fora_do_lugar(),
        };
        Ok(self.criar(no))
    }

    /// Valores entre parênteses. O parêntese final esquecido é fechado aqui.
    fn argumentos(&mut self, funcao: &str) -> Result<Vec<Indice>, Erro> {
        if !self.consumir(&Simbolo::Abre) {
            return erro(frase(
                format!("Abra um parêntese depois de {funcao}"),
                format!("Open a parenthesis after {funcao}"),
            ));
        }
        self.entrar()?;
        let mut valores = vec![self.soma()?];
        while self.consumir(&Simbolo::Separador) {
            valores.push(self.soma()?);
        }
        self.sair();
        if self.consumir(&Simbolo::Fecha) || self.atual().is_none() {
            Ok(valores)
        } else {
            self.fora_do_lugar()
        }
    }

    /// Reconhece `1,5×10^−7` como um número só.
    ///
    /// É o que [`crate::formato::para_campo`] escreve, e fazer a conta em duas
    /// operações erraria o último algarismo. Só vale onde juntar não muda a
    /// ordem das contas: depois de `÷` ou `^`, a regra geral manda.
    fn cientifico(&mut self, mantissa: &str) -> Result<Option<No>, Erro> {
        let antes = self.simbolos[..self.posicao]
            .iter()
            .rev()
            .find(|s| !matches!(s, Simbolo::Mais | Simbolo::Menos));
        if matches!(antes, Some(Simbolo::Dividido | Simbolo::Elevado)) {
            return Ok(None);
        }
        let (sinal, expoente, usados) = match &self.simbolos[self.posicao + 1..] {
            [
                Simbolo::Vezes,
                Simbolo::Numero(dez),
                Simbolo::Elevado,
                fim @ ..,
            ] if dez == "10" => match fim {
                [Simbolo::Menos, Simbolo::Numero(e), ..] => ("−", e.clone(), 6),
                [Simbolo::Numero(e), ..] => ("", e.clone(), 5),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        let depois = self.simbolos.get(self.posicao + usados);
        if expoente.contains('.') || matches!(depois, Some(Simbolo::Elevado | Simbolo::Exclamacao))
        {
            return Ok(None);
        }
        let zero = mantissa.bytes().all(|b| matches!(b, b'0' | b'.'));
        let potencia = match expoente.parse::<i32>() {
            _ if zero => 0,
            Ok(e) if sinal.is_empty() => e.min(MAIOR_POTENCIA_DE_DEZ),
            Ok(e) if e <= MAIOR_POTENCIA_DE_DEZ => -e,
            Err(_) if sinal.is_empty() => MAIOR_POTENCIA_DE_DEZ,
            // Pequeno demais para ler: a regra geral das contas resolve.
            _ => return Ok(None),
        };
        self.posicao += usados;
        let valor = ler_decimal(mantissa, potencia)?;
        let texto = format!(
            "{}×10^{sinal}{expoente}",
            mantissa.replace('.', &marca_decimal().to_string())
        );
        Ok(Some(No::Cientifico { valor, texto }))
    }

    /// Erro para um símbolo que não cabe onde está.
    fn fora_do_lugar<T>(&self) -> Result<T, Erro> {
        let antes = |simbolo| {
            erro(frase(
                format!("Falta um número antes de {simbolo}"),
                format!("A number is missing before {simbolo}"),
            ))
        };
        match self.atual() {
            None => erro(frase(
                "A expressão está incompleta: falta um número no fim",
                "The expression is incomplete: a number is missing at the end",
            )),
            Some(Simbolo::Fecha) if self.nivel == 0 => erro(frase(
                "Há um ) sem o ( correspondente: apague ou abra o parêntese",
                "There is a ) without its (: delete it or open the parenthesis",
            )),
            Some(Simbolo::Separador) if self.nivel == 0 => erro(frase(
                "O ; só separa os valores de C, A e CR",
                "The , only separates the values of C, A and CR",
            )),
            Some(Simbolo::Fecha) => antes(")"),
            Some(Simbolo::Separador) => antes(frase(";", ",")),
            Some(Simbolo::Vezes) => antes("×"),
            Some(Simbolo::Dividido) => antes("÷"),
            Some(Simbolo::Elevado) => antes("^"),
            Some(Simbolo::Exclamacao) => antes("!"),
            Some(_) => erro(frase(
                "Falta uma operação entre dois números",
                "An operation is missing between two numbers",
            )),
        }
    }
}

/// Decimal digitado, com ponto, vezes 10^`potencia`.
fn ler_decimal(literal: &str, potencia: i32) -> Result<Racional, Erro> {
    let (inteiro, decimal) = literal.split_once('.').unwrap_or((literal, ""));
    let casas = decimal.len() as i32;
    let valor = Racional::de_digitos(false, &format!("{inteiro}{decimal}"), potencia - casas);
    if valor.para_f64().0.is_finite() {
        Ok(valor)
    } else {
        erro(frase(
            "Há um número grande demais na expressão",
            "There is a number too large in the expression",
        ))
    }
}

// ---------------------------------------------------------------- cálculo

impl Arvore {
    fn calcular(&self, ans: Option<f64>) -> Result<Conta, Erro> {
        let mut valores: Vec<Valor> = Vec::with_capacity(self.nos.len());
        let mut escritos: Vec<Escrito> = Vec::with_capacity(self.nos.len());
        let mut passos = Vec::new();
        for no in &self.nos {
            let valor = self
                .calcular_no(no, &valores, ans)
                .map_err(|e| motivo(e, &valores))?;
            let total = valor.total();
            if total.valor.is_nan() {
                return erro(frase(
                    "Esta conta não tem resultado: confira os valores",
                    "This calculation has no result: check the values",
                ));
            }
            if total.valor.is_infinite() {
                return erro(frase("Resultado grande demais", "Result too large"));
            }
            if !total.erro.is_finite() {
                return Err(motivo(Erro(sem_algarismos().to_owned()), &valores));
            }
            // O último passo mostra o que está no visor.
            let escrito = if valores.len() + 1 == self.nos.len() {
                Escrito::novo(&valor)
            } else {
                Escrito::no_meio(&valor)
            };
            passos.extend(self.descrever(no, &valores, &escritos, &valor, &escrito));
            valores.push(valor);
            escritos.push(escrito);
        }
        match valores.last() {
            Some(resultado) => Conta::nova(resultado, passos).map_err(|e| motivo(e, &valores)),
            None => erro(frase("Digite uma expressão", "Type an expression")),
        }
    }

    fn calcular_no(&self, no: &No, valores: &[Valor], ans: Option<f64>) -> Result<Valor, Erro> {
        Ok(match no {
            No::Numero(valor) | No::Cientifico { valor, .. } => Valor::exato(valor.clone()),
            No::Constante(Constante::Pi) => {
                Valor::aproximado(Medida::arredondada(std::f64::consts::PI))
            }
            No::Constante(Constante::E) => {
                Valor::aproximado(Medida::arredondada(std::f64::consts::E))
            }
            No::Ans => match ans {
                Some(valor) if valor.is_finite() => Valor::guardado(valor),
                _ => {
                    return erro(frase(
                        "Ans está vazio: calcule antes, com =, um número que caiba nele",
                        "Ans is empty: first compute, with =, a number that fits in it",
                    ));
                }
            },
            No::Oposto(i) => valores[*i].oposto(),
            No::Fatorial(i) => {
                let n = natural(&valores[*i], frase("O fatorial", "The factorial"))?;
                Valor::de_inteiro(combinatoria::fatorial(n)?)
            }
            No::Contagem(c, n, k) => {
                let n = natural(&valores[*n], c.nome())?;
                let k = natural(&valores[*k], c.nome())?;
                Valor::de_inteiro(match c {
                    Contagem::Combinacao => combinatoria::combinacao(n, k)?,
                    Contagem::Arranjo => combinatoria::arranjo(n, k)?,
                    Contagem::ComRepeticao => combinatoria::combinacao_repeticao(n, k)?,
                })
            }
            No::Funcao(f, i) => match (f, &self.nos[*i]) {
                // Uma função desfaz a outra, e o argumento já foi aceito.
                (Funcao::Ln, No::Funcao(Funcao::Exp, x))
                | (Funcao::Exp, No::Funcao(Funcao::Ln, x)) => valores[*x].clone(),
                (Funcao::Ln, _) if self.e_constante_e(*i, valores) => Valor::natural(1),
                (Funcao::Exp, _) if valores[*i] == Valor::natural(1) => {
                    self.calcular_no(&No::Constante(Constante::E), valores, ans)?
                }
                (Funcao::Raiz, _) => valores[*i].raiz()?,
                (Funcao::Ln, _) => valores[*i].ln()?,
                (Funcao::Exp, _) => valores[*i].exp(),
                (Funcao::Phi, _) => valores[*i].phi(),
            },
            No::Binaria(operacao, i, j) => {
                let (a, b) = (&valores[*i], &valores[*j]);
                match operacao {
                    Operacao::Soma if self.cancelam(*i, *j, true, valores) => Valor::natural(0),
                    Operacao::Subtracao if self.cancelam(*i, *j, false, valores) => {
                        Valor::natural(0)
                    }
                    Operacao::Soma => a.mais(b),
                    Operacao::Subtracao => a.menos(b),
                    Operacao::Produto if i == j => self.quadrado(*i, valores)?,
                    Operacao::Produto => a.vezes(b),
                    Operacao::Divisao if i == j && a.sinal().is_some_and(|s| s != 0) => {
                        Valor::natural(1)
                    }
                    Operacao::Divisao => a.dividido_por(b)?,
                    Operacao::Potencia if *b == Valor::natural(2) => self.quadrado(*i, valores)?,
                    Operacao::Potencia => a.elevado_a(b)?,
                }
            }
        })
    }

    /// x², em que (√y)² é y.
    fn quadrado(&self, i: Indice, valores: &[Valor]) -> Result<Valor, Erro> {
        match self.nos[i] {
            No::Funcao(Funcao::Raiz, y) => Ok(valores[y].clone()),
            _ => valores[i].elevado_a(&Valor::natural(2)),
        }
    }

    /// O número e, escrito como `e` ou como `exp(1)`.
    fn e_constante_e(&self, i: Indice, valores: &[Valor]) -> bool {
        match self.nos[i] {
            No::Constante(Constante::E) => true,
            No::Funcao(Funcao::Exp, x) => valores[x] == Valor::natural(1),
            _ => false,
        }
    }

    /// Se as duas parcelas são a mesma conta com sinais opostos.
    fn cancelam(&self, i: Indice, j: Indice, soma: bool, valores: &[Valor]) -> bool {
        let sem_sinal = |mut i: Indice| {
            let mut negativo = false;
            while let No::Oposto(dentro) = self.nos[i] {
                (i, negativo) = (dentro, !negativo);
            }
            (i, negativo)
        };
        let ((i, a), (j, b)) = (sem_sinal(i), sem_sinal(j));
        let mesma = i == j || (self.e_constante_e(i, valores) && self.e_constante_e(j, valores));
        mesma && (a != b) == soma
    }
}

/// Os algarismos podem ter sumido por cancelamento ou porque um valor do meio,
/// como exp(−800), já não cabia em `f64`: a mensagem diz qual dos dois.
fn motivo(e: Erro, valores: &[Valor]) -> Erro {
    let pequeno = |v: &Valor| v.sinal().is_none() && v.total().erro <= f64::MIN_POSITIVE;
    if e.0 == sem_algarismos() && valores.iter().any(pequeno) {
        return Erro(pequeno_demais().to_owned());
    }
    e
}

/// Inteiro de 0 a 1000, a menos do erro da conta.
fn natural(valor: &Valor, quem: &str) -> Result<u32, Erro> {
    if let Some(n) = valor.natural_ate(1000) {
        return Ok(n);
    }
    let texto = Escrito::novo(valor).texto;
    // 4,99999999999999999999999999 se escreve 5, e não é 5.
    let perto = if texto.parse::<u32>().is_ok_and(|n| n <= 1000) {
        frase("um valor só perto de ", "a value only close to ")
    } else {
        ""
    };
    erro(frase(
        format!("{quem} pede inteiros de 0 a 1000, e recebeu {perto}{texto}"),
        format!("{quem} takes integers from 0 to 1000, and got {perto}{texto}"),
    ))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn valor(texto: &str) -> f64 {
        match resolver(texto, None) {
            Ok(conta) => conta.valor,
            Err(e) => panic!("{texto}: {e}"),
        }
    }

    fn mensagem(texto: &str) -> String {
        match resolver(texto, None) {
            Ok(conta) => panic!("{texto}: deveria dar erro, deu {}", conta.valor),
            Err(e) => e.0,
        }
    }

    #[test]
    fn precedencia() {
        let pi = std::f64::consts::PI;
        for (texto, esperado) in [
            ("2+3×4", 14.0),
            ("10−4−3", 3.0),
            ("8÷4÷2", 1.0),
            ("2^3^2", 512.0),
            ("−2^2", -4.0),
            ("(−2)^2", 4.0),
            ("2^−1", 0.5),
            ("2^−2^2", 0.0625),
            ("2×−3", -6.0),
            ("2−−3", 5.0),
            ("+2−+3", -1.0),
            ("−−−2", -2.0),
            // Produto implícito vale o mesmo que × e ÷.
            ("1÷2π", 0.5 * pi),
            ("6÷2(1+2)", 9.0),
            ("2^3(2)", 16.0),
            ("2(3)^2", 18.0),
            ("(2)3", 6.0),
            ("2√(9)", 6.0),
            ("2 √ ( 9 )", 6.0),
            // Do teclado do computador.
            ("8/4*3-1", 5.0),
            ("5,+,5", 5.5),
            ("((2+3", 5.0),
            ("0^0", 1.0),
            ("(−8)^3", -512.0),
        ] {
            assert_eq!(valor(texto), esperado, "{texto}");
        }
        assert_eq!(visor("2πe"), "17,07946845");
    }

    #[test]
    fn contagem_dentro_da_expressao() {
        for (texto, esperado) in [
            ("5!÷3!", 20.0),
            ("3!!", 720.0),
            ("−3!", -6.0),
            ("2^3!", 64.0),
            ("C(5;2", 10.0),
            ("C(2+3;1+1)", 10.0),
            ("A(5;2)", 20.0),
            ("CR(5;2)", 15.0),
            ("C(3;5)", 0.0),
            // 0,07×100 dá 7,000000000000001 em binário.
            ("(0,07×100)!", 5040.0),
        ] {
            assert_eq!(valor(texto), esperado, "{texto}");
        }
        assert_eq!(mensagem("1000!"), "Resultado grande demais");
        assert_eq!(mensagem("1000!÷998!"), "Resultado grande demais");
    }

    #[test]
    fn cancelamento_nao_deixa_ruido() {
        for texto in ["0,1+0,2−0,3", "−0,3+0,1+0,2", "√(2)^2−2", "0×−1"] {
            let v = valor(texto);
            assert!(v == 0.0 && v.is_sign_positive(), "{texto} = {v:e}");
        }
        // Diferenças verdadeiras ficam.
        assert_eq!(valor("9007199254740990−9007199254740989"), 1.0);
        assert!(valor("1,00000000000001−1") > 9e-15);
        assert!(valor("0−1,5×10^−300") < 0.0);
    }

    #[test]
    fn diferenca_verdadeira_nao_some() {
        for (texto, esperado) in [
            ("2^60+256−2^60", 256.0),
            ("10^16+2−10^16", 2.0),
            ("1+2^−52−1", f64::EPSILON),
            ("2^60×(1+2^−52)−2^60", 256.0),
            ("(−2)^61+512−(−2)^61", 512.0),
        ] {
            assert_eq!(valor(texto), esperado, "{texto}");
        }
        for (texto, esperado) in [
            ("1−Φ(8)", 6.220_960_574_271_784e-16),
            ("2(1−Φ(8))", 1.244_192_114_854_357e-15),
            ("1+10^−15−1", 1e-15),
        ] {
            let v = valor(texto);
            assert!((v / esperado - 1.0).abs() < 1e-12, "{texto} = {v:e}");
        }
    }

    #[test]
    fn cancelamento_de_decimais_da_zero() {
        for texto in [
            "0,1+0,2−0,3",
            "0,3−0,1×3",
            "1÷3×3−1",
            "√(2)^2−2",
            "ln(exp(3))−3",
        ] {
            assert_eq!(valor(texto), 0.0, "{texto}");
        }
        assert!(mensagem("1÷(0,1+0,2−0,3)").contains("dividir por zero"));
    }

    #[test]
    fn mostra_so_algarismos_garantidos() {
        for (texto, visor) in [
            ("1000000,1−1000000", "0,1"),
            ("1+10^−15−1", "1e−15"),
            ("0,1+0,2−0,3", "0"),
            ("1−Φ(8)", "6,220960574e−16"),
            ("2π", "6,283185307"),
            ("exp(1)", "2,718281828"),
            ("C(5;2)×C(4;1)÷C(9;3)", "0,4761904762"),
            ("C(1000;500)", "2,702882409e299"),
            ("100!÷98!", "9900"),
            ("0,07×100", "7"),
            ("2^60+256−2^60", "256"),
            ("1÷3−0,3333333333", "3,333333333e−11"),
        ] {
            let conta = resolver(texto, None).unwrap();
            assert_eq!(conta.texto(10), visor, "{texto} ± {:e}", conta.erro);
        }
    }

    fn visor(texto: &str) -> String {
        match resolver(texto, None) {
            Ok(conta) => conta.texto(10),
            Err(e) => panic!("{texto}: {e}"),
        }
    }

    /// docs/pareceres/fase-1.md, defeitos 1 e 2.
    #[test]
    fn exemplos_do_parecer() {
        for (texto, certo) in [
            ("100!−100!+1", "1"),
            ("10^23−10^23+5", "5"),
            ("exp(40)−exp(40)+2", "2"),
            ("1÷3×10^20−1÷3×10^20+7", "7"),
            ("10^16+1−10^16", "1"),
            ("20!+1−20!", "1"),
            ("3×10^16+2−3×10^16−1", "1"),
            ("(10^16+1−10^16)×5+3", "8"),
            ("10^15+0,1−10^15", "0,1"),
            ("10^16+0,1−10^16", "0,1"),
            ("1÷(10^16+1−10^16)", "1"),
            ("0,1+0,2−0,3", "0"),
            ("1000000,1−1000000", "0,1"),
            ("1−Φ(8)", "6,220960574e−16"),
            ("−Φ(8)+1", "6,220960574e−16"),
            ("0+1−Φ(8)", "6,220960574e−16"),
            ("2×(1−Φ(8))", "1,244192115e−15"),
            ("Φ(9)−1", "−1,128588406e−19"),
            ("Φ(9)−Φ(8)", "6,219831986e−16"),
            ("1+4×10^−16−1", "4e−16"),
        ] {
            assert_eq!(visor(texto), certo, "{texto}");
        }
    }

    #[test]
    fn o_que_se_prova_igual_da_zero() {
        for texto in [
            "exp(40)−exp(40)",
            "−exp(40)+exp(40)",
            "−π−(−π)",
            "ln(e)−1",
            "exp(1)−e",
            "ln(exp(1))−1",
            "exp(ln(7))−7",
            "√(2)×√(2)−2",
            "√(2,25)−1,5",
            "√(4÷9)−2÷3",
            "exp(3)÷exp(3)−1",
            "(√(2)−√(2))×π",
            "(1+2^−80)^3−1−3×2^−80−3×2^−160−2^−240",
        ] {
            let conta = resolver(texto, None).unwrap();
            assert_eq!((conta.valor, conta.erro), (0.0, 0.0), "{texto}");
        }
    }

    #[test]
    fn o_que_nao_se_sabe_e_recusado() {
        for texto in [
            "exp(40)+2−exp(40)",
            "√(2)×√(3)−√(6)",
            "2−2^0,5×2^0,5",
            "ln(2)+ln(3)−ln(6)",
            // O divisor pode ser zero: não é “dividir por zero”.
            "1÷(√(2)×√(3)−√(6))",
            "ln(√(2)×√(3)−√(6))",
            "√(√(2)×√(3)−√(6))+5",
            "(√(2)×√(3)−√(6))^−1",
        ] {
            assert_eq!(mensagem(texto), SEM_ALGARISMOS, "{texto}");
        }
        // No meio da conta não atrapalha: o que sobra tem algarismos certos.
        assert_eq!(visor("√(2)×√(3)−√(6)+1000"), "1000");
        // O fim da faixa do f64 não é cancelamento.
        for (texto, certo) in [
            ("5×10^−324", "5e−324"),
            ("10^−400×10^300×10^100", "1"),
            ("10^−400", "1e−400"),
            ("exp(−1000)+1", "1"),
        ] {
            assert_eq!(visor(texto), certo, "{texto}");
        }
        for texto in [
            "exp(−1000)",
            "Φ(−39)",
            "exp(−700)×exp(−100)",
            "Φ(40)−1",
            "1÷exp(−1000)",
            "exp(−800)×exp(700)",
            "ln(10^−400)",
            "√(3×10^−400)",
        ] {
            assert_eq!(mensagem(texto), PEQUENO_DEMAIS, "{texto}");
        }
        assert!(mensagem("exp(−1000)!").contains("pede inteiros"));
    }

    #[test]
    fn perto_de_um_guarda_os_algarismos() {
        // Conferido com 60 dígitos em Python.
        for (texto, certo) in [
            ("1−Φ(8)^20", "1,244192115e−14"),
            ("ln(Φ(8))", "−6,220960574e−16"),
            ("ln(1+10^−20)", "1e−20"),
            ("exp(10^−20)−1", "1e−20"),
            ("1−Φ(8)×Φ(9)", "6,222089163e−16"),
            ("(1+1÷10^9)^(10^9)", "2,718281827"),
            ("(1+10^−20)^(10^20)", "2,718281828"),
            ("(−1−10^−20)^(10^20+1)", "−2,718281828"),
        ] {
            assert_eq!(visor(texto), certo, "{texto}");
        }
    }

    #[test]
    fn valor_e_erro_devolvidos() {
        let c = |texto: &str| resolver(texto, None).unwrap();
        assert_eq!((c("1÷3").valor, c("1÷3").erro), (1.0 / 3.0, 0.0));
        assert_eq!(c("1000000,1−1000000").valor, 0.1);
        assert_eq!(c("π").valor, std::f64::consts::PI);
        // Sobram quatro algarismos: o ruído depois deles não vai para Ans.
        let conta = c("exp(20)−485165195");
        assert_eq!(conta.valor.to_string().len(), conta.texto(17).len());
        assert!(conta.erro > 0.0);
    }

    #[test]
    fn ans_repete_o_visor() {
        let depois = |texto: &str, ans: f64| resolver(texto, Some(ans)).unwrap().texto(10);
        for texto in [
            "1000000,1−1000000",
            "1÷3−0,3333333333",
            "exp(20)−485165195",
            "π×10^10−31415926535",
            "2÷3",
            "√(2)",
            "Φ(−8)",
            "0,12345678905",
            "7×10^−320",
        ] {
            let conta = resolver(texto, None).unwrap();
            assert_eq!(depois("Ans", conta.valor), conta.texto(10), "{texto}");
        }
        assert_eq!(depois("Ans×10", valor("1000000,1−1000000")), "1");
        assert_eq!(depois("Ans×3", valor("1÷3")), "1");
        assert_eq!(depois("Ans−0,3", valor("0,1+0,2")), "0");
    }

    #[test]
    fn fracao_so_do_que_e_exato() {
        let f = |texto: &str| resolver(texto, None).unwrap().fracao();
        assert_eq!(f("C(5;2)×C(4;1)÷C(9;3)").as_deref(), Some("10/21"));
        assert_eq!(f("−0,5").as_deref(), Some("−1/2"));
        assert_eq!(f("√(4÷9)").as_deref(), Some("2/3"));
        assert_eq!(f("1−0,99999").as_deref(), Some("1/100000"));
        for texto in ["1÷100001", "10^15+0,5", "3", "π", "√(2)÷2", "2^0,5"] {
            assert_eq!(f(texto), None, "{texto}");
        }
    }

    fn contas(texto: &str) -> Vec<String> {
        let conta = resolver(texto, None).unwrap();
        conta.passos.into_iter().map(|p| p.conta).collect()
    }

    #[test]
    fn passos_com_cancelamento_se_refazem() {
        for (texto, esperado) in [
            (
                "1−Φ(8)",
                vec![
                    "Φ(8) = 1 − 6,2209605742718e−16",
                    "1 − (1 − 6,2209605742718e−16) = 6,2209605742718e−16",
                ],
            ),
            (
                "2(1−Φ(8))",
                vec![
                    "Φ(8) = 1 − 6,2209605742718e−16",
                    "1 − (1 − 6,2209605742718e−16) = 6,2209605742718e−16",
                    "2 × (6,2209605742718e−16) = 1,24419211485436e−15",
                ],
            ),
            (
                "10^16+0,1−10^16",
                vec![
                    "10^16 = 10000000000000000",
                    "10000000000000000 + 0,1 = 10000000000000000,1",
                    "10000000000000000,1 − 10000000000000000 = 0,1",
                ],
            ),
            // A mesma parte é calculada uma vez.
            (
                "2^60+256−2^60",
                vec![
                    "2^60 = 1152921504606846976",
                    "1152921504606846976 + 256 = 1152921504606847232",
                    "1152921504606847232 − 1152921504606846976 = 256",
                ],
            ),
            (
                "1÷3−0,3333333333",
                vec![
                    "1 ÷ 3 = 0,333333333333333",
                    "0,3333333333333333333333333333333333333333 − 0,3333333333 = 3,33333333333333e−11",
                ],
            ),
        ] {
            assert_eq!(contas(texto), esperado, "{texto}");
        }
        assert_eq!(contas("Φ(8)"), ["Φ(8) = 0,999999999999999"]);
        assert_eq!(
            contas("3+10^20+π")[2],
            "100000000000000000003 + 3,14159265358979 = 1e20"
        );
        assert_eq!(
            contas("1−Φ(6)"),
            [
                "Φ(6) = 0,999999999013412",
                "1 − (1 − 9,865876450377e−10) = 9,865876450377e−10"
            ]
        );
        let passos = resolver("100!+1−100!", None).unwrap().passos;
        assert!(passos[1].titulo.contains("não chega"), "{passos:?}");
        assert!(passos[2].titulo.contains("não cabem"), "{passos:?}");
        // Sem algarismo certo, o passo não anuncia um zero.
        let passos = contas("(√(2)×√(3)−√(6)+1000)×(ln(2)+ln(3)−ln(6)+1)");
        assert!(passos.iter().all(|p| !p.ends_with("= 0")), "{passos:?}");
        assert!(
            passos
                .iter()
                .any(|p| p.contains('≈') || p.contains("cancelaram"))
        );
    }

    /// Com inteiros e potências de 2, enquanto cada conta cabe exata em `f64`
    /// o resultado é o da aritmética inteira, por maior que seja o cancelamento.
    #[test]
    fn inteiros_dao_a_conta_exata() {
        let exato = |v: i128| (v as f64) as i128 == v && v.abs() < 1 << 120;
        let mut estado = 0x1234_5678_9ABC_DEF1_u64;
        let mut sortear = |ate: u64| {
            estado ^= estado << 13;
            estado ^= estado >> 7;
            estado ^= estado << 17;
            (estado >> 16) % ate
        };
        let (mut conferidas, mut canceladas) = (0, 0);
        for _ in 0..20_000 {
            let mut texto = "0".to_owned();
            let mut total = 0_i128;
            let mut parcelas: Vec<(String, i128, bool)> = Vec::new();
            for _ in 0..=sortear(6) {
                let (parcela, v) = match sortear(4) {
                    0 => {
                        let bits = 1 + sortear(40);
                        let n = sortear(1 << bits);
                        (n.to_string(), i128::from(n))
                    }
                    1 => {
                        let n = sortear(90);
                        (format!("2^{n}"), 1_i128 << n)
                    }
                    2 => {
                        let (n, k) = (sortear(1000), sortear(60));
                        (format!("{n}×2^{k}"), i128::from(n) << k)
                    }
                    // Desfaz a maior parcela, para que haja cancelamento.
                    _ => match parcelas.iter().max_by_key(|p| p.1) {
                        Some((p, v, _)) => (p.clone(), *v),
                        None => continue,
                    },
                };
                let soma = match parcelas.iter().max_by_key(|p| p.1) {
                    Some((p, _, soma)) if *p == parcela => !soma,
                    _ => sortear(2) == 0,
                };
                let novo = if soma { total + v } else { total - v };
                if !exato(novo) {
                    continue;
                }
                total = novo;
                texto = format!("{texto}{}{parcela}", if soma { '+' } else { '−' });
                parcelas.push((parcela, v, soma));
            }
            let maior = parcelas.iter().map(|p| p.1).max().unwrap_or(0);
            canceladas += usize::from(total != 0 && total.abs() < maior >> 45);
            let fator = i128::from(sortear(9)) - 4;
            if exato(total * fator) {
                texto = format!("({texto})×({fator})");
                total *= fator;
            }
            assert_eq!(valor(&texto) as i128, total, "{texto}");
            conferidas += 1;
        }
        assert!(conferidas == 20_000 && canceladas > 100, "{canceladas}");
    }

    #[test]
    fn potencia_de_dez_e_um_numero_so() {
        assert_eq!(valor("1,1×10^−7"), 1.1e-7);
        assert_eq!(valor("−1,1×10^23"), -1.1e23);
        assert_eq!(valor("2×1,1×10^3"), 2200.0);
        // Aqui juntar mudaria a conta.
        assert_eq!(valor("6÷2×10^3"), 3000.0);
        assert_eq!(valor("6÷−2×10^3"), -3000.0);
        assert_eq!(valor("2^3×10^2"), 800.0);
        assert_eq!(valor("2^−1×10^2"), 50.0);
        assert_eq!(valor("3×10^2^2"), 30000.0);
        assert_eq!(valor("3×10^3!"), 3e6);
        assert_eq!(visor("4×10^0,5"), "12,64911064");
        assert_eq!(
            mensagem("1×10^999"),
            "Há um número grande demais na expressão"
        );
    }

    #[test]
    fn mensagens_dizem_o_que_corrigir() {
        for (texto, parte) in [
            ("", "Digite"),
            ("   ", "Digite"),
            ("1+", "incompleta"),
            ("2×(", "incompleta"),
            ("2×÷3", "antes de ÷"),
            ("()", "antes de )"),
            ("C(;2)", "antes de ;"),
            ("!", "antes de !"),
            ("1÷0", "dividir por zero"),
            ("0^−1", "divisão por zero"),
            ("(1+2))", "sem o ("),
            (")", "sem o ("),
            ("C(5)", "C(5;2)"),
            ("C(5;2;1)", "C(5;2)"),
            ("√(4;2)", "um valor só"),
            ("(1;2)", "só separa"),
            ("1;2", "só separa"),
            ("√9", "Abra um parêntese"),
            ("2 3", "Falta uma operação"),
            ("(2 3)", "Falta uma operação"),
            ("1,5e3", "×10^"),
            ("1.5", "vírgula"),
            ("1,2,3", "duas vírgulas"),
            (",", "vírgula sem número"),
            ("sen(1)", "“sen”"),
            ("2#3", "“#”"),
            ("2\u{0}3", "invisível"),
            ("(−3)!", "0 a 1000"),
            ("2,5!", "2,5"),
            ("1001!", "0 a 1000"),
            ("4,99999999999999999999!", "0 a 1000"),
            ("C(−1;2)", "0 a 1000"),
            ("√(−1)", "negativo"),
            ("ln(0)", "maior que zero"),
            ("(−8)^(1÷3)", "expoente inteiro"),
            ("10^200×10^200", "grande demais"),
            ("exp(1000)", "grande demais"),
            ("Ans+1", "Ans"),
        ] {
            let m = mensagem(texto);
            assert!(m.contains(parte), "{texto}: {m}");
        }
    }

    #[test]
    fn ans() {
        assert_eq!(resolver("2Ans^2", Some(-3.0)).unwrap().valor, 18.0);
        assert_eq!(resolver("Ans", Some(1.5e-7)).unwrap().valor, 1.5e-7);
        assert!(resolver("Ans", Some(f64::NAN)).is_err());
    }

    /// Roda numa pilha pequena: se a leitura ou a destruição gastasse pilha
    /// por símbolo, o teste derrubaria o processo.
    #[test]
    fn repeticoes_sem_fim_nao_estouram_a_pilha() {
        let rodar = || {
            for n in [99, 100, 101, 999, 5_000, 200_000] {
                for (antes, meio, depois) in [
                    ("(", "1", ""),
                    ("(", "1", ")"),
                    ("(", "", ""),
                    ("−", "1", ""),
                    ("+", "1", ""),
                    ("1^", "1", ""),
                    ("1^−", "1", ""),
                    ("", "1", "!"),
                    ("", "1", "^"),
                    ("1+", "1", ""),
                    ("1÷", "1", ""),
                    ("", "", "(1)"),
                    ("√(", "1", ""),
                    ("C(", "1", ";1)"),
                    ("", "", "π"),
                    ("", "", "9"),
                    ("", "", ","),
                    ("", "", ")"),
                ] {
                    let texto = format!("{}{meio}{}", antes.repeat(n), depois.repeat(n));
                    let resultado = resolver(&texto, None);
                    if n >= 5_000 {
                        assert!(resultado.is_err(), "{antes}{meio}{depois} × {n}");
                    }
                }
            }
        };
        std::thread::Builder::new()
            .stack_size(1024 * 1024)
            .spawn(rodar)
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(valor(&format!("{}1", "(".repeat(MAIOR_NIVEL))), 1.0);
        assert!(mensagem(&format!("{}1", "(".repeat(MAIOR_NIVEL + 1))).contains("divida"));
        assert!(mensagem(&format!("1{}", "^1".repeat(MAIOR_NIVEL + 1))).contains("divida"));
        // Largura não é profundidade.
        assert_eq!(valor(&format!("1{}", "+1".repeat(400))), 401.0);
        assert_eq!(valor(&"(1)".repeat(300)), 1.0);
    }

    /// A janela recalcula a cada tecla: a conta mais cara que cabe no texto
    /// não pode travar, nem sem otimização.
    #[test]
    fn pior_caso_nao_trava() {
        let repetir = |parte: &dyn Fn(usize) -> String| -> String {
            let mut texto = "1".to_owned();
            for i in 0.. {
                let mais = parte(i);
                if texto.chars().count() + mais.chars().count() > MAIOR_TEXTO {
                    break;
                }
                texto.push_str(&mais);
            }
            texto
        };
        let casos: [(&str, String); 12] = [
            (
                "combinações",
                repetir(&|i| format!("+C({};{})", 999 - i, 499 - i)),
            ),
            (
                "inversos",
                repetir(&|i| format!("+1÷C({};{})", 999 - i, 499 - i)),
            ),
            (
                "razões",
                repetir(&|i| format!("×C({};499)÷C({};498)", 999 - i, 998 - i)),
            ),
            (
                "potências",
                repetir(&|i| format!("+,{}^{}", 3 + i % 7, 999 - i)),
            ),
            ("fatoriais", repetir(&|i| format!("+1÷{}!", 170 - i % 160))),
            (
                "raízes",
                repetir(&|i| format!("+√({}^{})", 2 + i % 7, 300 - i)),
            ),
            ("somas curtas", format!(",7^999{}", "+1".repeat(490))),
            ("divisões", format!(",7^999{}", "÷3÷7".repeat(240))),
            ("decimal longo", format!("({},1)^9", "3".repeat(290))),
            ("dízimas", repetir(&|i| format!("+1÷{}", 9973 - 2 * i))),
            ("normais", repetir(&|i| format!("×Φ({})", 1 + i % 9))),
            (
                "quadrados",
                format!("{}Φ(8){}", "(".repeat(90), "^2)".repeat(90)),
            ),
        ];
        for (nome, texto) in casos {
            let inicio = std::time::Instant::now();
            let conta = resolver(&texto, None);
            let gasto = inicio.elapsed();
            println!("{nome}: {gasto:?} {:?}", conta.map(|c| c.valor));
            assert!(gasto.as_secs_f64() < 2.0, "{nome}: {gasto:?}");
        }
    }

    /// Sorteia textos com pedaços da gramática e caracteres quaisquer.
    #[test]
    fn nenhum_texto_causa_panico() {
        let pedacos = [
            "1",
            "2,5",
            "0",
            ",",
            "1000",
            "+",
            "−",
            "-",
            "×",
            "÷",
            "^",
            "!",
            "(",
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
            " ",
            "é",
            "\u{0}",
            "👩‍🔬",
            "٣",
            "\u{202e}",
            "ﬁ",
            "²",
            "e\u{301}",
            ".",
            "C",
            "√",
            "\n",
            "∞",
        ];
        let mut estado = 0x2545_F491_4F6C_DD1D_u64;
        let mut certos = 0;
        for _ in 0..20_000 {
            let mut texto = String::new();
            for _ in 0..=(estado % 9) {
                estado ^= estado << 13;
                estado ^= estado >> 7;
                estado ^= estado << 17;
                texto.push_str(pedacos[(estado >> 20) as usize % pedacos.len()]);
            }
            match resolver(&texto, Some(2.0)) {
                Ok(conta) => {
                    certos += 1;
                    assert!(conta.valor.is_finite(), "{texto}");
                }
                Err(e) => assert!(
                    !e.0.is_empty() && !e.0.contains("NaN") && !e.0.contains("inf"),
                    "{texto}: {e}"
                ),
            }
        }
        assert!(certos > 100, "o sorteio quase não gerou expressões válidas");
    }

    #[test]
    fn passos_na_ordem_das_contas() {
        assert_eq!(contas("2+3×4"), ["3 × 4 = 12", "2 + 12 = 14"]);
        assert_eq!(contas("2^3^2"), ["3^2 = 9", "2^9 = 512"]);
        assert_eq!(contas("−2^2"), ["2^2 = 4", "−(4) = −4"]);
        assert_eq!(contas("2×−3"), ["2 × (−3) = −6"]);
        assert_eq!(
            contas("C(5;2)×C(4;1)÷C(9;3)"),
            [
                "C(5; 2) = 10",
                "C(4; 1) = 4",
                "10 × 4 = 40",
                "C(9; 3) = 84",
                "40 ÷ 84 = 0,476190476190476"
            ]
        );
        assert_eq!(contas("1,5×10^−7"), ["1,5×10^−7 = 1,5e−7"]);
        assert!(contas("5").is_empty());
    }

    /// Cada passo, relido como expressão, dá o resultado que ele anuncia.
    #[test]
    fn passos_refeitos_a_mao() {
        for texto in [
            "C(5;2)×C(4;1)÷C(9;3)",
            "2π^2−√(7)÷3",
            "−(2−5)^3×1,5×10^−7",
            "exp(−20)×10!^3÷−7",
            "Φ(−8)+Φ(1,96)^2",
            "ln(3)(1÷3+2)^−4",
            "3(1−Φ(7,5))÷(1−Φ(8))",
            "Φ(9)−Φ(8)",
            "10^20+1,25−10^20",
            "(2÷7−0,2857142857)^2",
        ] {
            let conta = resolver(texto, None).unwrap();
            let mut ultimo = f64::NAN;
            for passo in &conta.passos {
                let (esquerda, direita) = passo.conta.split_once(" = ").unwrap();
                let reler = |t: &str| {
                    // Notação do visor de volta para a da expressão.
                    let t = t
                        .replace("; ", ";")
                        .replace("exp", "#")
                        .replace('e', "×10^")
                        .replace('#', "exp");
                    valor(&t)
                };
                let (refeito, anunciado) = (reler(esquerda), reler(direita));
                assert!(
                    (refeito - anunciado).abs() <= 1e-12 * anunciado.abs(),
                    "{texto}: {}",
                    passo.conta
                );
                ultimo = anunciado;
            }
            assert!(
                (ultimo - conta.valor).abs() <= 1e-14 * conta.valor.abs(),
                "{texto}"
            );
        }
    }
}
