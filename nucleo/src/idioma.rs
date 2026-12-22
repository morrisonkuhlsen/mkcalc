//! Idioma dos textos e dos números. Cada frase fica ao lado da tradução, onde é
//! usada: assim uma não muda sem a outra.
//!
//! O idioma é escolhido uma vez, quando o programa abre. Vale por thread, para
//! um teste em inglês não mudar os que rodam ao mesmo tempo.

use std::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Idioma {
    #[default]
    Portugues,
    Ingles,
}

thread_local! {
    static ATUAL: Cell<Idioma> = const { Cell::new(Idioma::Portugues) };
}

pub fn usar(idioma: Idioma) {
    ATUAL.set(idioma);
}

#[must_use]
pub fn ingles() -> bool {
    ATUAL.get() == Idioma::Ingles
}

/// O texto no idioma atual.
pub fn frase<T>(portugues: T, ingles_: T) -> T {
    if ingles() { ingles_ } else { portugues }
}

/// `1,5` em português e `1.5` em inglês.
#[must_use]
pub fn marca_decimal() -> char {
    frase(',', '.')
}

/// Entre os valores de uma função: `C(5; 2)`, porque a vírgula já é a marca
/// decimal, e `C(5, 2)`.
#[must_use]
pub fn separador() -> char {
    frase(';', ',')
}
