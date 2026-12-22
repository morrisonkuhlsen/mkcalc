//! As cores de `comum::paleta` no terminal.

use comum::paleta::{self, Paleta};
use ratatui::style::Color;

pub struct Cores {
    pub fundo: Color,
    pub linha: Color,
    pub texto: Color,
    pub secundario: Color,
    pub destaque: Color,
    pub sobre_destaque: Color,
    pub erro: Color,
}

const fn de_paleta(p: &Paleta) -> Cores {
    Cores {
        fundo: Color::from_u32(p.fundo),
        linha: Color::from_u32(p.linha),
        texto: Color::from_u32(p.texto),
        secundario: Color::from_u32(p.secundario),
        destaque: Color::from_u32(p.destaque),
        sobre_destaque: Color::from_u32(p.sobre_destaque),
        erro: Color::from_u32(p.erro),
    }
}

const CLARO: Cores = de_paleta(&paleta::CLARO);
const ESCURO: Cores = de_paleta(&paleta::ESCURO);

/// Terminal sem 24 bits trocaria as cores por outras, às vezes ilegíveis: ali
/// valem as do próprio terminal, e o tema é o dele.
const DO_TERMINAL: Cores = Cores {
    fundo: Color::Reset,
    linha: Color::DarkGray,
    texto: Color::Reset,
    secundario: Color::Reset,
    destaque: Color::Blue,
    sobre_destaque: Color::White,
    erro: Color::Red,
};

pub const fn cores(todas: bool, escuro: bool) -> &'static Cores {
    match (todas, escuro) {
        (false, _) => &DO_TERMINAL,
        (true, true) => &ESCURO,
        (true, false) => &CLARO,
    }
}

/// O terminal diz que mostra as cores de 24 bits.
pub fn tem_todas() -> bool {
    std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit")
}
