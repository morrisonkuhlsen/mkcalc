//! A calculadora dentro do terminal. Aqui se traduz tecla em comando; a conta
//! mora no `nucleo` e o que a calculadora lembra, em `comum::estado`.

mod cores;
mod imagem;
mod tela;
#[cfg(test)]
mod testes;

use std::io::{self, stdout};

use comum::estado::{Aba, Comando, Estado};
use comum::idioma::{self, Idioma};
use comum::paleta::{CLARO, ESCURO};
use imagem::{Imagem, Protocolo, Tinta};
use nucleo::modo::Acao;
use ratatui::crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::layout::{Position, Rect};

/// Linhas que o Page Down e a roda do mouse andam no painel.
const PAGINA: usize = 8;
const RODA: usize = 3;

/// Quem recebe as setas e o Enter. O número é o item escolhido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Foco {
    Campos,
    /// Posição entre as funções visíveis.
    Funcoes(usize),
    Historico(usize),
    Menu(usize),
}

/// O que um clique pode acertar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Alvo {
    Comando(Comando),
    Menu,
}

struct Terminal {
    estado: Estado,
    foco: Foco,
    /// Primeira linha visível do painel.
    rolagem: usize,
    /// Terminal pequeno: o painel não cabe ao lado e ocupa a tela quando pedido.
    painel_cheio: bool,
    /// O último desenho mostrou o painel junto com a calculadora.
    painel_cabe: bool,
    /// O terminal mostra imagens.
    imagens: bool,
    /// Onde a logo cabe no visor. Sem lugar, o nome vai no título.
    logo: Option<Rect>,
    /// Funções por linha no último desenho: as setas andam na mesma grade.
    colunas: usize,
    alvos: Vec<(Rect, Alvo)>,
    todas_as_cores: bool,
    sair: bool,
}

impl Terminal {
    fn novo(mut estado: Estado, todas_as_cores: bool) -> Self {
        // O terminal não conta se é claro ou escuro; a maioria é escura.
        estado.escuro = Some(true);
        Self {
            estado,
            foco: Foco::Campos,
            rolagem: 0,
            painel_cheio: false,
            painel_cabe: true,
            imagens: false,
            logo: None,
            colunas: 1,
            alvos: Vec::new(),
            todas_as_cores,
            sair: false,
        }
    }

    /// Funções que valem a pena mostrar: `+` ou `(` a pessoa digita direto.
    fn funcoes(&self) -> Vec<usize> {
        let digitavel = |texto: &str| {
            let mut letras = texto.chars();
            let unica = letras.next().filter(|_| letras.next().is_none());
            unica.is_some_and(|c| c.is_ascii() || "−×÷".contains(c))
        };
        let teclas = self.estado.modo().teclas().iter().enumerate();
        teclas
            .filter(|(_, t)| !matches!(t.acao, Acao::Insere(texto) if digitavel(texto)))
            .map(|(i, _)| i)
            .collect()
    }

    /// A cor do texto secundário, como na janela.
    fn tinta_da_logo(&self) -> Tinta {
        let escuro = self.estado.escuro.unwrap_or(true);
        let paleta = if escuro { &ESCURO } else { &CLARO };
        let rgb = |cor: u32| {
            let [_, r, g, b] = cor.to_be_bytes();
            [r, g, b]
        };
        Tinta {
            logo: rgb(paleta.secundario),
            fundo: rgb(paleta.fundo),
        }
    }

    fn executa(&mut self, comando: Comando) {
        self.estado.executa(comando);
        // Outra conta ou outra aba: o painel volta ao começo.
        if !matches!(comando, Comando::GuardaMemoria | Comando::AlternaTema) {
            self.rolagem = 0;
        }
    }

    /// Devolve se é preciso desenhar de novo.
    fn evento(&mut self, evento: &Event) -> bool {
        match evento {
            Event::Key(tecla) if tecla.kind != KeyEventKind::Release => self.tecla(tecla),
            Event::Paste(texto) => {
                self.foco = Foco::Campos;
                for c in texto.chars() {
                    self.estado.digita(c);
                }
                self.rolagem = 0;
            }
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    self.clique(Position::new(mouse.column, mouse.row));
                }
                MouseEventKind::ScrollDown => self.rolagem = self.rolagem.saturating_add(RODA),
                MouseEventKind::ScrollUp => self.rolagem = self.rolagem.saturating_sub(RODA),
                _ => return false,
            },
            Event::Resize(..) => {}
            _ => return false,
        }
        true
    }

    fn clique(&mut self, onde: Position) {
        // O último desenhado está por cima.
        let alvo = self.alvos.iter().rev().find(|(r, _)| r.contains(onde));
        let alvo = alvo.map(|(_, a)| *a);
        self.foco = match alvo {
            Some(Alvo::Menu) if !matches!(self.foco, Foco::Menu(_)) => {
                Foco::Menu(self.estado.atual())
            }
            _ => Foco::Campos,
        };
        if let Some(Alvo::Comando(comando)) = alvo {
            if matches!(comando, Comando::Restaura(_)) {
                self.painel_cheio = false;
            }
            self.executa(comando);
        }
    }

    fn tecla(&mut self, tecla: &KeyEvent) {
        let control = tecla.modifiers.contains(KeyModifiers::CONTROL);
        let alt = tecla.modifiers.contains(KeyModifiers::ALT);
        // Control e Alt juntos são o AltGr do Windows, que escreve caracteres.
        if control != alt {
            if control && matches!(tecla.code, KeyCode::Char('q' | 'c' | 'Q' | 'C')) {
                self.sair = true;
            }
            return;
        }
        match tecla.code {
            KeyCode::F(2) => {
                self.foco = match self.foco {
                    Foco::Menu(_) => Foco::Campos,
                    _ => Foco::Menu(self.estado.atual()),
                };
            }
            KeyCode::F(3) => self.executa(Comando::AlternaTema),
            KeyCode::PageDown => self.rolagem = self.rolagem.saturating_add(PAGINA),
            KeyCode::PageUp => self.rolagem = self.rolagem.saturating_sub(PAGINA),
            // Com o menu aberto, o resto da tela espera.
            _ if matches!(self.foco, Foco::Menu(_)) => self.anda_ou_entra(tecla.code),
            KeyCode::F(4) => self.troca_painel(),
            KeyCode::F(5) => self.executa(Comando::TrocaSinal),
            KeyCode::F(6) => self.executa(Comando::GuardaMemoria),
            KeyCode::F(7) => self.executa(Comando::UsaMemoria),
            KeyCode::Tab => self.campo(Comando::ProximoCampo),
            KeyCode::BackTab => self.campo(Comando::CampoAnterior),
            KeyCode::Char('=') => self.campo(Comando::Iguala),
            KeyCode::Char(c) => {
                if self.estado.digita(c) {
                    self.foco = Foco::Campos;
                    self.rolagem = 0;
                }
            }
            KeyCode::Backspace => self.campo(Comando::Apaga),
            KeyCode::Delete if matches!(self.foco, Foco::Historico(_)) => {
                self.campo(Comando::LimpaHistorico);
            }
            KeyCode::Delete => self.campo(Comando::Limpa),
            code => self.anda_ou_entra(code),
        }
    }

    /// Comando que age nos campos, e devolve as setas a eles.
    fn campo(&mut self, comando: Comando) {
        self.foco = Foco::Campos;
        self.executa(comando);
    }

    /// Setas, Enter e Esc: dependem de quem tem o foco.
    fn anda_ou_entra(&mut self, code: KeyCode) {
        if code == KeyCode::Esc {
            if self.foco == Foco::Campos {
                self.painel_cheio = false;
            }
            self.foco = Foco::Campos;
            return;
        }
        match self.foco {
            Foco::Campos => match code {
                KeyCode::Left => self.executa(Comando::CampoAnterior),
                KeyCode::Right => self.executa(Comando::ProximoCampo),
                KeyCode::Enter => self.executa(Comando::Iguala),
                KeyCode::Down => {
                    let funcoes = self.funcoes();
                    let teclas = self.estado.modo().teclas();
                    let acesa = funcoes.iter().position(|i| self.estado.acesa(&teclas[*i]));
                    if !funcoes.is_empty() {
                        self.foco = Foco::Funcoes(acesa.unwrap_or(0));
                    }
                }
                _ => {}
            },
            Foco::Funcoes(i) => {
                let funcoes = self.funcoes();
                let ultima = funcoes.len().saturating_sub(1);
                self.foco = match code {
                    KeyCode::Left => Foco::Funcoes(i.saturating_sub(1)),
                    KeyCode::Right => Foco::Funcoes((i + 1).min(ultima)),
                    KeyCode::Up if i < self.colunas => Foco::Campos,
                    KeyCode::Up => Foco::Funcoes(i - self.colunas),
                    KeyCode::Down if i + self.colunas <= ultima => Foco::Funcoes(i + self.colunas),
                    KeyCode::Enter => {
                        if let Some(funcao) = funcoes.get(i) {
                            self.executa(Comando::Funcao(*funcao));
                        }
                        Foco::Campos
                    }
                    _ => self.foco,
                };
            }
            Foco::Historico(i) => {
                let ultimo = self.estado.historico().len().saturating_sub(1);
                match code {
                    KeyCode::Up => self.foco = Foco::Historico(i.saturating_sub(1)),
                    KeyCode::Down => self.foco = Foco::Historico((i + 1).min(ultimo)),
                    KeyCode::Enter => {
                        self.painel_cheio = false;
                        self.campo(Comando::Restaura(i));
                    }
                    _ => {}
                }
            }
            Foco::Menu(i) => {
                let ultimo = self.estado.modos().len().saturating_sub(1);
                match code {
                    KeyCode::Up => self.foco = Foco::Menu(i.saturating_sub(1)),
                    KeyCode::Down => self.foco = Foco::Menu((i + 1).min(ultimo)),
                    KeyCode::Enter => self.campo(Comando::EscolheModo(i)),
                    _ => {}
                }
            }
        }
    }

    /// F4: passo a passo, histórico e, se o painel tomou a tela, a calculadora.
    fn troca_painel(&mut self) {
        let abrir = !self.painel_cabe && !self.painel_cheio;
        if abrir {
            self.painel_cheio = true;
        } else if self.estado.aba == Aba::Passos {
            self.executa(Comando::MostraAba(Aba::Historico));
        } else {
            self.painel_cheio = false;
            self.executa(Comando::MostraAba(Aba::Passos));
        }
        let ha = self.estado.aba == Aba::Historico && !self.estado.historico().is_empty();
        self.foco = if ha { Foco::Historico(0) } else { Foco::Campos };
    }
}

/// Lê os argumentos. `Err` traz o texto a mostrar em vez de abrir, e se é erro.
fn argumentos(lista: impl Iterator<Item = String>) -> Result<Idioma, (String, bool)> {
    let mut idioma = idioma::do_sistema(Idioma::Ingles);
    let mut lista = lista;
    let uso = "Usage: termical [--lang en|pt]\n\nA probability and statistics calculator for the terminal.\n\n  --lang en|pt   interface language (or set TERMICAL_LANG)\n  --version      show the version\n  --help         show this help";
    while let Some(argumento) = lista.next() {
        let valor = match argumento.as_str() {
            "--help" | "-h" => return Err((uso.to_owned(), false)),
            "--version" | "-V" => {
                return Err((
                    concat!("termical ", env!("CARGO_PKG_VERSION")).to_owned(),
                    false,
                ));
            }
            "--lang" => lista.next(),
            outro => outro.strip_prefix("--lang=").map(str::to_owned),
        };
        idioma = valor
            .and_then(|v| idioma::ler(&v))
            .ok_or_else(|| (uso.to_owned(), true))?;
    }
    Ok(idioma)
}

fn main() -> io::Result<()> {
    match argumentos(std::env::args().skip(1)) {
        Ok(escolhido) => idioma::usar(escolhido),
        Err((texto, false)) => {
            println!("{texto}");
            return Ok(());
        }
        Err((texto, true)) => {
            eprintln!("{texto}");
            std::process::exit(2);
        }
    }
    let Some(estado) = Estado::novo(nucleo::modo::modos()) else {
        return Err(io::Error::other("a calculadora não tem nenhum modo"));
    };
    let mut calculadora = Terminal::novo(estado, cores::tem_todas());
    let mut terminal = ratatui::try_init()?;
    // O ratatui devolve o terminal se o programa quebrar, mas não o mouse.
    let depois = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |motivo| {
        let _ = execute!(stdout(), DisableMouseCapture, DisableBracketedPaste);
        depois(motivo);
    }));
    // Antes de ligar o mouse, para só a resposta do terminal chegar. Sem ela, a
    // calculadora abre igual, com o nome no lugar da logo.
    let protocolo = calculadora
        .todas_as_cores
        .then(|| imagem::protocolo().ok().flatten())
        .flatten();
    calculadora.imagens = protocolo.is_some();
    let fim = execute!(stdout(), EnableMouseCapture, EnableBracketedPaste)
        .and_then(|()| roda(&mut terminal, &mut calculadora, protocolo));
    if protocolo == Some(Protocolo::Kitty) {
        let _ = imagem::apaga(&mut stdout());
    }
    let _ = execute!(stdout(), DisableMouseCapture, DisableBracketedPaste);
    ratatui::try_restore()?;
    fim
}

fn roda(
    terminal: &mut ratatui::DefaultTerminal,
    c: &mut Terminal,
    protocolo: Option<Protocolo>,
) -> io::Result<()> {
    let mut logo = protocolo.map(Imagem::nova);
    while !c.sair {
        let quadro = terminal.draw(|quadro| c.desenha(quadro))?;
        if let Some(logo) = &mut logo {
            let tinta = c.tinta_da_logo();
            logo.atualiza(&mut stdout().lock(), quadro.buffer, c.logo, tinta)?;
        }
        // Espera parado: sem tecla nem mouse, não gasta processador.
        loop {
            let evento = event::read()?;
            if let (Event::Resize(..), Some(logo)) = (&evento, &mut logo) {
                logo.esquece();
            }
            if c.evento(&evento) {
                break;
            }
        }
    }
    Ok(())
}
