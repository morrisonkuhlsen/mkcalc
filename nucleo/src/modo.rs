//! Contrato entre o cálculo e a interface.
//!
//! Um modo descreve suas teclas e campos e calcula uma [`Saida`]. A interface
//! desenha qualquer modo a partir disso, sem `match` por modo.

use std::fmt;

/// Tecla de função de um modo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tecla {
    /// Identificador estável, usado no histórico e nos testes.
    pub id: &'static str,
    /// Texto curto na tecla.
    pub rotulo: &'static str,
    /// Nome por extenso, para dica e leitor de tela.
    pub nome: &'static str,
}

/// Campo que o usuário preenche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Campo {
    pub id: String,
    pub rotulo: String,
    pub padrao: String,
}

/// O que a interface entrega para o cálculo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entrada {
    pub tecla: String,
    /// Pares (id do campo, texto digitado).
    pub campos: Vec<(String, String)>,
    /// Texto da lista, nos modos que têm lista.
    pub lista: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Resultado {
    /// `texto` é o que aparece no visor; `valor` alimenta MS e Ans.
    Numero {
        texto: String,
        valor: f64,
    },
    Intervalo {
        de: f64,
        ate: f64,
    },
    /// Linhas da matriz, todas do mesmo tamanho.
    Matriz(Vec<Vec<f64>>),
    Texto(String),
}

/// Descrição do gráfico em coordenadas dos dados. Quem desenha é a interface.
#[derive(Debug, Clone, PartialEq)]
pub enum Grafico {
    Curva {
        pontos: Vec<(f64, f64)>,
        destaque: Vec<(f64, f64)>,
    },
    Barras {
        barras: Vec<(f64, f64)>,
        destaque: Vec<(f64, f64)>,
    },
    Dispersao {
        pontos: Vec<(f64, f64)>,
        reta: Option<(f64, f64)>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passo {
    pub titulo: String,
    pub conta: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Saida {
    /// Linha pequena acima do resultado, como `P(X > 1,96), X ~ N(0; 1)`.
    pub linha: String,
    pub resultado: Resultado,
    pub passos: Vec<Passo>,
    /// Pares (nome, valor) mostrados no painel.
    pub fatos: Vec<(String, String)>,
    pub grafico: Option<Grafico>,
}

/// Erro de entrada, já escrito para o usuário ler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erro(pub String);

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Erro {}

pub trait Modo {
    fn id(&self) -> &'static str;
    fn titulo(&self) -> &'static str;
    fn resumo(&self) -> &'static str;
    fn teclas(&self) -> &'static [Tecla];
    /// Campos dependem da tecla escolhida.
    fn campos(&self, tecla: &str) -> Vec<Campo>;
    /// # Errors
    /// Devolve [`Erro`] quando a entrada não permite o cálculo.
    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro>;
}

/// Modos disponíveis, na ordem do menu. Cada fase acrescenta os seus aqui.
#[must_use]
pub fn modos() -> Vec<Box<dyn Modo>> {
    Vec::new()
}
