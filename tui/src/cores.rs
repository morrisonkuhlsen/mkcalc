//! As cores de `comum::paleta` no terminal.

use comum::paleta::{self, Paleta};
use ratatui::style::{Color, Modifier, Style};

pub struct Cores {
    pub fundo: Color,
    pub linha: Color,
    pub texto: Color,
    pub secundario: Color,
    /// Tecla sem uso no momento.
    pub apagada: Style,
    pub destaque: Color,
    pub sobre_destaque: Color,
    pub erro: Color,
}

/// 40% da cor sobre o fundo, como na janela. O `DIM` não serve aqui: há terminal
/// que só escurece, e no tema claro a tecla apagada saltaria aos olhos.
const fn apaga(cor: u32, fundo: u32) -> Color {
    let [_, r, g, b] = cor.to_be_bytes();
    let [_, fr, fg, fb] = fundo.to_be_bytes();
    const fn mistura(cor: u8, fundo: u8) -> u8 {
        ((cor as u16 * 2 + fundo as u16 * 3) / 5) as u8
    }
    Color::Rgb(mistura(r, fr), mistura(g, fg), mistura(b, fb))
}

const fn de_paleta(p: &Paleta) -> Cores {
    Cores {
        fundo: Color::from_u32(p.fundo),
        linha: Color::from_u32(p.linha),
        texto: Color::from_u32(p.texto),
        secundario: Color::from_u32(p.secundario),
        apagada: Style::new().fg(apaga(p.secundario, p.fundo)),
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
    apagada: Style::new().add_modifier(Modifier::DIM),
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

/// O terminal diz que mostra as cores de 24 bits. O do Windows mostra, mas não
/// define `COLORTERM`.
pub fn tem_todas() -> bool {
    std::env::var("COLORTERM").is_ok_and(|v| v == "truecolor" || v == "24bit")
        || crate::imagem::no_windows_terminal()
}
