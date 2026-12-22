//! Que idioma usar, pelo que o sistema diz.

use std::env;

pub use nucleo::idioma::{Idioma, usar};

/// `pt`, `pt_BR.UTF-8` ou `en-US`. `None` para um idioma que ainda não existe aqui.
#[must_use]
pub fn ler(codigo: &str) -> Option<Idioma> {
    let lingua = codigo.split(['_', '-', '.', '@']).next()?;
    match lingua.to_ascii_lowercase().as_str() {
        "pt" => Some(Idioma::Portugues),
        "en" => Some(Idioma::Ingles),
        _ => None,
    }
}

/// A variável do programa vale mais que as do sistema, na ordem do POSIX.
/// Outra língua cai no inglês; sem nenhuma variável, como no Windows, vale `padrao`.
#[must_use]
pub fn do_sistema(padrao: Idioma) -> Idioma {
    escolhe(|nome| env::var(nome).ok(), padrao)
}

fn escolhe(le: impl Fn(&str) -> Option<String>, padrao: Idioma) -> Idioma {
    ["TERMICAL_LANG", "LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(le)
        .find(|valor| !valor.is_empty())
        .map_or(padrao, |valor| ler(&valor).unwrap_or(Idioma::Ingles))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn idioma_pelo_ambiente() {
        use Idioma::{Ingles, Portugues};
        for (variaveis, esperado) in [
            (vec![("LANG", "pt_BR.UTF-8")], Portugues),
            (vec![("LANG", "pt_PT")], Portugues),
            (vec![("LANG", "C")], Ingles),
            (vec![("LANG", "de_DE.UTF-8")], Ingles),
            (vec![("LC_ALL", ""), ("LANG", "pt_BR")], Portugues),
            (vec![("LC_ALL", "en_US"), ("LANG", "pt_BR")], Ingles),
            (
                vec![("TERMICAL_LANG", "pt"), ("LC_ALL", "en_US")],
                Portugues,
            ),
        ] {
            let le = |nome: &str| {
                let achada = variaveis.iter().find(|(n, _)| *n == nome);
                achada.map(|(_, v)| (*v).to_owned())
            };
            assert_eq!(escolhe(le, Ingles), esperado, "{variaveis:?}");
        }
        assert_eq!(escolhe(|_| None, Portugues), Portugues);
    }
}
