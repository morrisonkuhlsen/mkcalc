//! As cores do DESIGN, em `0xrrggbb`. Nenhum outro arquivo escreve uma delas.

pub struct Paleta {
    pub fundo: u32,
    pub fundo_teclado: u32,
    pub tecla: u32,
    pub linha: u32,
    pub texto: u32,
    pub secundario: u32,
    pub destaque: u32,
    pub sobre_destaque: u32,
    pub erro: u32,
}

pub const CLARO: Paleta = Paleta {
    fundo: 0xeff1f5,
    fundo_teclado: 0xccd0da,
    tecla: 0xe1e5ec,
    linha: 0xccd0da,
    texto: 0x303446,
    secundario: 0x5c5f77,
    destaque: 0xb84a00,
    sobre_destaque: 0xffffff,
    erro: 0xb00d2f,
};

pub const ESCURO: Paleta = Paleta {
    fundo: 0x1e1e2e,
    fundo_teclado: 0x11111b,
    tecla: 0x313244,
    linha: 0x313244,
    texto: 0xcdd6f4,
    secundario: 0xa6adc8,
    destaque: 0xfab387,
    sobre_destaque: 0x11111b,
    erro: 0xf38ba8,
};
