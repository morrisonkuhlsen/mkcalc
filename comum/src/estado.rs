//! O que a calculadora sabe e o que cada comando muda. Não conhece janela.

use std::collections::{HashMap, VecDeque};

use nucleo::expressao::nomes_em_simbolos;
use nucleo::formato::{numero, para_campo};
use nucleo::idioma::{frase, ingles, marca_decimal, separador};
use nucleo::modo::{Acao, Campo, Entrada, Erro, Modo, Resultado, Saida, Tecla, TipoCampo};

pub const LIMITE_NUMERO: usize = 12;
const LIMITE_TEXTO: usize = 60;
const LIMITE_HISTORICO: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aba {
    Passos,
    Historico,
}

/// Tudo o que um botão pode pedir. Mouse e teclado passam por aqui.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comando {
    Digita(char),
    Apaga,
    Limpa,
    TrocaSinal,
    CampoAnterior,
    ProximoCampo,
    GuardaMemoria,
    UsaMemoria,
    Iguala,
    Campo(usize),
    Funcao(usize),
    AlternaMenu,
    AlternaTema,
    AlternaPainel,
    EscolheModo(usize),
    MostraAba(Aba),
    Restaura(usize),
    LimpaHistorico,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Copia {
    Resultado,
    /// Com a conta na frente: `C(5; 2) = 10`.
    Conta,
}

/// Item do histórico: o que mostrar e o que é preciso para voltar a ele.
#[derive(Debug, Clone, PartialEq)]
pub struct Guardado {
    pub linha: String,
    pub resultado: String,
    modo: usize,
    tecla: &'static str,
    valores: HashMap<String, String>,
    ans: Option<f64>,
}

/// Tecla e campos de um modo, lembrados quando a pessoa sai e volta.
#[derive(Default)]
struct Lembranca {
    tecla: &'static str,
    valores: HashMap<String, String>,
}

pub struct Estado {
    modos: Vec<Box<dyn Modo>>,
    lembrancas: Vec<Lembranca>,
    atual: usize,
    campos: Vec<Campo>,
    ativo: usize,
    /// O campo acabou de receber o foco: o próximo dígito substitui o valor.
    fresco: bool,
    memoria: Option<f64>,
    ans: Option<f64>,
    /// `Ans` que a conta na tela usa. Só muda quando a pessoa edita ou repete o
    /// `=`; senão `Ans+1` mudaria sozinho no visor logo depois do `=`.
    ans_da_conta: Option<f64>,
    historico: VecDeque<Guardado>,
    /// Modo e entrada do resultado guardado: a conta só se refaz se mudarem.
    calculado: (usize, Entrada),
    resultado: Result<Saida, Erro>,
    /// O que foi copiado desde a última mudança.
    copiado: Option<Copia>,
    pub menu: bool,
    pub painel: bool,
    pub aba: Aba,
    /// `None` segue o sistema.
    pub escuro: Option<bool>,
}

impl Estado {
    /// `None` quando não há modo nenhum para mostrar.
    pub fn novo(modos: Vec<Box<dyn Modo>>) -> Option<Self> {
        let lembrancas = modos
            .iter()
            .map(|m| Lembranca {
                tecla: m
                    .teclas()
                    .iter()
                    .find(|t| t.acao == Acao::Escolhe)
                    .map_or("", |t| t.id),
                valores: HashMap::new(),
            })
            .collect::<Vec<_>>();
        let primeira = lembrancas.first()?.tecla;
        let campos = modos.first()?.campos(primeira);
        let mut estado = Self {
            modos,
            lembrancas,
            atual: 0,
            campos,
            ativo: 0,
            fresco: true,
            memoria: None,
            ans: None,
            ans_da_conta: None,
            historico: VecDeque::new(),
            calculado: (0, Entrada::default()),
            resultado: Err(Erro(String::new())),
            copiado: None,
            menu: false,
            painel: true,
            aba: Aba::Passos,
            escuro: None,
        };
        estado.calculado.1 = estado.monta_entrada();
        estado.resultado = estado.modo().calcular(&estado.calculado.1);
        Some(estado)
    }

    pub fn modos(&self) -> &[Box<dyn Modo>] {
        &self.modos
    }

    pub fn atual(&self) -> usize {
        self.atual
    }

    pub fn modo(&self) -> &dyn Modo {
        self.modos[self.atual].as_ref()
    }

    pub fn campos(&self) -> &[Campo] {
        &self.campos
    }

    pub fn ativo(&self) -> usize {
        self.ativo
    }

    pub fn valor(&self, i: usize) -> &str {
        let campo = &self.campos[i];
        self.lembrancas[self.atual]
            .valores
            .get(&campo.id)
            .unwrap_or(&campo.padrao)
    }

    pub fn memoria(&self) -> Option<f64> {
        self.memoria
    }

    pub fn historico(&self) -> &VecDeque<Guardado> {
        &self.historico
    }

    pub fn resultado(&self) -> &Result<Saida, Erro> {
        &self.resultado
    }

    fn tipo(&self) -> Option<TipoCampo> {
        self.campos.get(self.ativo).map(|c| c.tipo)
    }

    /// A tecla é a conta do modo neste momento.
    pub fn acesa(&self, tecla: &Tecla) -> bool {
        tecla.acao == Acao::Escolhe && tecla.id == self.lembrancas[self.atual].tecla
    }

    /// O comando faz alguma coisa agora. Se não faz, a tecla fica apagada.
    pub fn disponivel(&self, comando: Comando) -> bool {
        match comando {
            Comando::CampoAnterior | Comando::ProximoCampo => self.campos.len() > 1,
            Comando::GuardaMemoria => self.valor_do_resultado().is_some(),
            Comando::UsaMemoria => self.memoria.is_some() && self.tipo().is_some(),
            Comando::Funcao(i) => self.modo().teclas().get(i).is_some_and(|t| match t.acao {
                Acao::Escolhe => true,
                Acao::Insere(_) => self.tipo() == Some(TipoCampo::Texto),
            }),
            Comando::Digita(_) | Comando::Apaga | Comando::Limpa | Comando::TrocaSinal => {
                self.tipo().is_some()
            }
            Comando::Campo(i) => i < self.campos.len(),
            Comando::EscolheModo(i) => i < self.modos.len(),
            Comando::Restaura(i) => i < self.historico.len(),
            // Com erro na tela, `=` só serve se um Ans mais novo puder resolvê-lo.
            Comando::Iguala => self.resultado.is_ok() || self.ans != self.ans_da_conta,
            Comando::AlternaMenu
            | Comando::AlternaTema
            | Comando::AlternaPainel
            | Comando::MostraAba(_)
            | Comando::LimpaHistorico => true,
        }
    }

    pub fn executa(&mut self, comando: Comando) {
        if !self.disponivel(comando) {
            return;
        }
        self.copiado = None;
        match comando {
            Comando::Digita(c) => {
                self.digita(c);
            }
            Comando::Apaga => self.apaga(),
            Comando::Limpa => self.escreve(String::new()),
            Comando::TrocaSinal => self.troca_sinal(),
            Comando::CampoAnterior => self.anda(self.campos.len() - 1),
            Comando::ProximoCampo => self.anda(1),
            Comando::GuardaMemoria => self.memoria = self.valor_do_resultado(),
            Comando::UsaMemoria => self.usa_memoria(),
            Comando::Iguala => self.iguala(),
            Comando::Campo(i) => {
                self.ativo = i;
                self.fresco = true;
            }
            Comando::Funcao(i) => self.funcao(i),
            Comando::AlternaMenu => self.menu = !self.menu,
            Comando::AlternaTema => self.escuro = Some(!self.escuro.unwrap_or(false)),
            Comando::AlternaPainel => self.painel = !self.painel,
            Comando::EscolheModo(i) => {
                self.menu = false;
                self.atual = i;
                self.aba = Aba::Passos;
                self.recomeca();
                self.recalcula();
            }
            Comando::MostraAba(aba) => self.aba = aba,
            Comando::Restaura(i) => self.restaura(i),
            Comando::LimpaHistorico => self.historico.clear(),
        }
    }

    /// Texto para a área de transferência: o resultado e, no segundo pedido
    /// seguido, a conta junto. `None` quando não há resultado.
    pub fn copia(&mut self) -> Option<String> {
        let saida = self.resultado.as_ref().ok()?;
        let resultado = em_texto(&saida.resultado);
        let (copiado, texto) = if self.copiado == Some(Copia::Resultado) {
            let linha = saida.linha.trim_end_matches([' ', '=']);
            (Copia::Conta, format!("{linha} = {resultado}"))
        } else {
            (Copia::Resultado, resultado)
        };
        self.copiado = Some(copiado);
        Some(para_colar(&texto))
    }

    /// Confirmação da última cópia, até a próxima mudança.
    pub fn aviso_de_copia(&self) -> Option<&'static str> {
        Some(match self.copiado? {
            Copia::Resultado => frase(
                "Resultado copiado. F8 de novo copia com a conta",
                "Result copied. F8 again copies it with the expression",
            ),
            Copia::Conta => frase("Conta e resultado copiados", "Expression and result copied"),
        })
    }

    fn valor_do_resultado(&self) -> Option<f64> {
        match &self.resultado {
            Ok(Saida {
                resultado: Resultado::Numero { valor, .. },
                ..
            }) => *valor,
            _ => None,
        }
    }

    /// Escreve um caractere do teclado, físico ou da tela. Devolve se ele serve
    /// no campo ativo.
    pub fn digita(&mut self, c: char) -> bool {
        self.copiado = None;
        match self.tipo() {
            None => false,
            Some(TipoCampo::Numero) => self.digita_numero(c),
            Some(TipoCampo::Texto) => {
                let c = match c {
                    '-' => '−',
                    '*' => '×',
                    '/' => '÷',
                    // Em inglês o ponto é a marca decimal e a vírgula separa.
                    '.' if !ingles() => ',',
                    ';' if ingles() => ',',
                    c => c,
                };
                let serve = c.is_ascii_digit()
                    || c.is_alphabetic()
                    || c == marca_decimal()
                    || "+−×÷^!();,√".contains(c);
                if serve {
                    self.insere(c.encode_utf8(&mut [0; 4]));
                }
                serve
            }
        }
    }

    fn digita_numero(&mut self, c: char) -> bool {
        let base = if self.fresco {
            ""
        } else {
            self.valor(self.ativo)
        };
        let marca = marca_decimal();
        let novo = match c {
            '0'..='9' => match base {
                "0" => c.to_string(),
                "−0" => format!("−{c}"),
                _ => format!("{base}{c}"),
            },
            // Em inglês a vírgula seria a dos milhares: 1,000 não pode virar 1.
            ',' if ingles() => return false,
            ',' | '.' => match base {
                "" | "−" => format!("{base}0{marca}"),
                _ if base.contains(marca) => base.to_owned(),
                _ => format!("{base}{marca}"),
            },
            // No meio do número o sinal não quer dizer nada: fica como está.
            '-' | '−' if base.is_empty() => "−".to_owned(),
            '-' | '−' => base.to_owned(),
            _ => return false,
        };
        if novo.chars().count() <= LIMITE_NUMERO {
            self.escreve(novo);
        }
        true
    }

    /// Acrescenta ao campo de texto. Um operador logo ao entrar continua a conta;
    /// o resto substitui o que estava lá.
    fn insere(&mut self, texto: &str) {
        let continua = texto.starts_with(['+', '−', '×', '÷', '^', '!', ';', ')'])
            || (ingles() && texto.starts_with(','));
        let base = if self.fresco && !continua {
            ""
        } else {
            self.valor(self.ativo)
        };
        // `sqrt` vira `√` assim que a palavra se completa.
        let novo = nomes_em_simbolos(&format!("{base}{texto}"));
        if novo.chars().count() <= LIMITE_TEXTO {
            self.escreve(novo);
        }
    }

    fn apaga(&mut self) {
        let mut novo = self.valor(self.ativo).to_owned();
        let inteiro = (self.tipo() == Some(TipoCampo::Texto))
            .then(|| {
                self.modo()
                    .teclas()
                    .iter()
                    .filter_map(|t| match t.acao {
                        Acao::Insere(texto) if novo.ends_with(texto) => Some(texto.len()),
                        _ => None,
                    })
                    .max()
            })
            .flatten();
        match inteiro {
            Some(n) if n > 0 => novo.truncate(novo.len() - n),
            _ => {
                novo.pop();
            }
        }
        self.escreve(novo);
    }

    fn troca_sinal(&mut self) {
        if self.tipo() == Some(TipoCampo::Texto) {
            return self.insere("−");
        }
        let valor = self.valor(self.ativo);
        let novo = match valor.strip_prefix(['−', '-']) {
            Some(resto) => resto.to_owned(),
            None => format!("−{valor}"),
        };
        self.escreve(novo);
    }

    fn escreve(&mut self, novo: String) {
        let id = self.campos[self.ativo].id.clone();
        self.lembrancas[self.atual].valores.insert(id, novo);
        self.fresco = false;
        self.recalcula();
    }

    fn anda(&mut self, passo: usize) {
        self.ativo = (self.ativo + passo) % self.campos.len();
        self.fresco = true;
    }

    fn usa_memoria(&mut self) {
        let (Some(valor), Some(tipo)) = (self.memoria, self.tipo()) else {
            return;
        };
        let texto = para_campo(valor, tipo);
        match tipo {
            TipoCampo::Numero => {
                self.escreve(texto);
                self.fresco = true;
            }
            TipoCampo::Texto => self.insere(&texto),
        }
    }

    fn funcao(&mut self, i: usize) {
        match self.modo().teclas()[i] {
            Tecla {
                acao: Acao::Insere(texto),
                ..
            } => self.insere(texto),
            Tecla { id, .. } => {
                self.lembrancas[self.atual].tecla = id;
                self.aba = Aba::Passos;
                self.recomeca();
                self.recalcula();
            }
        }
    }

    fn iguala(&mut self) {
        // Apertar `=` de novo repete a conta com o Ans que ela mesma produziu.
        self.ans_da_conta = self.ans;
        self.recalcula_se_mudou();
        let Ok(saida) = &self.resultado else { return };
        let lembranca = &self.lembrancas[self.atual];
        let novo = Guardado {
            linha: saida.linha.clone(),
            resultado: em_texto(&saida.resultado),
            modo: self.atual,
            tecla: lembranca.tecla,
            valores: lembranca.valores.clone(),
            ans: self.ans_da_conta,
        };
        self.historico
            .retain(|h| h.linha != novo.linha || h.resultado != novo.resultado);
        self.historico.push_front(novo);
        self.historico.truncate(LIMITE_HISTORICO);
        // Sem valor, como em 1000!, Ans fica vazio: manter o anterior faria a
        // próxima conta usar um número que não é o do visor.
        self.ans = self.valor_do_resultado();
        self.fresco = true;
        self.aba = Aba::Historico;
    }

    fn restaura(&mut self, i: usize) {
        let h = self.historico[i].clone();
        self.menu = false;
        self.atual = h.modo;
        self.lembrancas[h.modo] = Lembranca {
            tecla: h.tecla,
            valores: h.valores,
        };
        self.aba = Aba::Passos;
        self.recomeca();
        self.ans_da_conta = h.ans;
        self.recalcula_se_mudou();
        // Volta também o Ans de que a conta depende: senão `=` ou um dígito a
        // mais refaria a conta com outro número. As outras contas não mexem nele.
        let sem_ans = Entrada {
            ans: None,
            ..self.calculado.1.clone()
        };
        if h.ans.is_some() && self.modo().calcular(&sem_ans) != self.resultado {
            self.ans = h.ans;
        }
    }

    /// Relê os campos e volta ao primeiro.
    fn recomeca(&mut self) {
        self.campos = self.modo().campos(self.lembrancas[self.atual].tecla);
        self.ativo = 0;
        self.fresco = true;
    }

    fn recalcula(&mut self) {
        self.ans_da_conta = self.ans;
        self.recalcula_se_mudou();
    }

    fn recalcula_se_mudou(&mut self) {
        let pedido = (self.atual, self.monta_entrada());
        if pedido != self.calculado {
            self.resultado = self.modo().calcular(&pedido.1);
            self.calculado = pedido;
        }
    }

    fn monta_entrada(&self) -> Entrada {
        Entrada {
            tecla: self.lembrancas[self.atual].tecla.to_owned(),
            campos: (0..self.campos.len())
                .map(|i| (self.campos[i].id.clone(), self.valor(i).to_owned()))
                .collect(),
            lista: String::new(),
            ans: self.ans_da_conta,
        }
    }
}

pub const ALGARISMOS_INTERVALO: usize = 7;
pub const ALGARISMOS_MATRIZ: usize = 4;

/// Com o sinal de menos do teclado, que planilhas e programas entendem.
pub fn para_colar(texto: &str) -> String {
    texto.replace('−', "-")
}

/// Resultado numa linha só.
pub fn em_texto(resultado: &Resultado) -> String {
    match resultado {
        Resultado::Numero { texto, .. } | Resultado::Texto(texto) => texto.clone(),
        Resultado::Intervalo { de, ate } => format!(
            "[{}{} {}]",
            numero(*de, ALGARISMOS_INTERVALO),
            separador(),
            numero(*ate, ALGARISMOS_INTERVALO)
        ),
        Resultado::Matriz(linhas) => {
            let linhas: Vec<String> = linhas
                .iter()
                .map(|l| {
                    let celulas: Vec<String> =
                        l.iter().map(|v| numero(*v, ALGARISMOS_MATRIZ)).collect();
                    celulas.join(" ")
                })
                .collect();
            format!("[{}]", linhas.join("; "))
        }
    }
}
