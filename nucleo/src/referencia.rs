//! Porta de entrada do harness: liga o nome usado em `referencia/*.tsv` à
//! função que o programa de fato usa.
//!
//! Só chame funções do núcleo aqui. Nada de fórmula, tabela ou valor fixo.
//! `None` quer dizer "ainda não existe" e faz o teste da fase falhar.

use crate::modo::Erro;

/// Funções em ponto flutuante. Formato dos argumentos: `docs/ESPEC.md`.
#[must_use]
pub fn numerico(_funcao: &str, _args: &[f64]) -> Option<Result<Vec<f64>, Erro>> {
    None
}

/// Contagem exata. Devolve todos os dígitos, sem separador.
#[must_use]
pub fn exato(_funcao: &str, _args: &[u32]) -> Option<Result<String, Erro>> {
    None
}

/// Expressão livre, na sintaxe da calculadora.
#[must_use]
pub fn expressao(_texto: &str) -> Option<Result<f64, Erro>> {
    None
}
