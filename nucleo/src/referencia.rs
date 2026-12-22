//! Porta de entrada do harness: liga o nome usado em `referencia/*.tsv` à
//! função que o programa de fato usa.
//!
//! Só chame funções do núcleo aqui. Nada de fórmula, tabela ou valor fixo.
//! `None` quer dizer "ainda não existe" e faz o teste da fase falhar.

use crate::modo::Erro;
use crate::{combinatoria, expressao as analisador};

/// Funções em ponto flutuante. Formato dos argumentos: `docs/ESPEC.md`.
#[must_use]
pub fn numerico(_funcao: &str, _args: &[f64]) -> Option<Result<Vec<f64>, Erro>> {
    None
}

/// Contagem exata. Devolve todos os dígitos, sem separador.
#[must_use]
pub fn exato(funcao: &str, args: &[u32]) -> Option<Result<String, Erro>> {
    let valor = match (funcao, args) {
        ("fat", &[n]) => combinatoria::fatorial(n),
        ("ate", &[n, ultimo]) => combinatoria::fatorial_ate(n, ultimo),
        ("arr", &[n, k]) => combinatoria::arranjo(n, k),
        ("comb", &[n, k]) => combinatoria::combinacao(n, k),
        ("rep", &[n, k]) => combinatoria::combinacao_repeticao(n, k),
        ("pot", &[n, k]) => combinatoria::potencia(n, k),
        ("circ", &[n]) => combinatoria::circular(n),
        ("pr", &[a, b, c]) => combinatoria::permutacao_repeticao(a, b, c),
        ("des", &[n]) => combinatoria::desarranjo(n),
        ("sti", &[n, k]) => combinatoria::stirling2(n, k),
        ("cat", &[n]) => combinatoria::catalan(n),
        _ => return None,
    };
    Some(valor.map(|v| v.to_string()))
}

/// Expressão livre, na sintaxe da calculadora.
#[must_use]
pub fn expressao(texto: &str) -> Option<Result<f64, Erro>> {
    Some(analisador::resolver(texto, None).map(|conta| conta.valor))
}
