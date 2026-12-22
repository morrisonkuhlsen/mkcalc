//! A calculadora dentro do terminal. Aqui se traduz tecla em comando; a conta
//! mora no `nucleo` e o que a calculadora lembra, em `comum::estado`.

mod consulta;
mod cores;
mod direto;
mod imagem;
mod tela;
#[cfg(test)]
mod testes;

use std::io::{self, IsTerminal, Write, stdout};
use std::process::ExitCode;

use comum::estado::{Aba, Comando, Estado};
use comum::idioma::{self, Idioma};
use comum::paleta::{CLARO, ESCURO};
use direto::Formato;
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
    /// Texto que espera ir para a área de transferência.
    copiar: Option<String>,
    sair: bool,
}

impl Terminal {
    fn novo(mut estado: Estado, todas_as_cores: bool) -> Self {
        // Até o terminal dizer que é claro; a maioria é escura.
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
            copiar: None,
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
            KeyCode::F(8) => self.copiar = self.estado.copia(),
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

const USO: &str = "\
Usage: termical [options] [expression]

A probability and statistics calculator for the terminal.
With an expression, prints the result and exits. Without one, reads one per
line from a pipe, or opens the calculator.

  --steps        print the steps too
  --json         print one JSON object per expression: text, value and steps
  --lang en|pt   language of texts and numbers (or set TERMICAL_LANG)
  --version      show the version
  --help         show this help

  termical 'C(52,5)'
  termical --steps '1-phi(8)'
  echo '0.1+0.2-0.3' | termical";

/// O que a linha de comando pede.
#[derive(Debug, PartialEq, Eq)]
struct Pedido {
    idioma: Idioma,
    /// A conta a fazer sem abrir a tela.
    texto: Option<String>,
    formato: Formato,
}

/// Lê os argumentos. `Err` traz o texto a mostrar em vez de abrir, e se é erro.
fn argumentos(mut lista: impl Iterator<Item = String>) -> Result<Pedido, (String, bool)> {
    let errado = || (USO.to_owned(), true);
    let mut idioma = idioma::do_sistema(Idioma::Ingles);
    let mut formato = Formato::default();
    // Sem aspas, `5 - 3` chega em três argumentos.
    let mut partes: Vec<String> = Vec::new();
    while let Some(argumento) = lista.next() {
        match argumento.as_str() {
            "--help" | "-h" => return Err((USO.to_owned(), false)),
            "--version" | "-V" => {
                return Err((
                    concat!("termical ", env!("CARGO_PKG_VERSION")).to_owned(),
                    false,
                ));
            }
            "--steps" => formato.passos = true,
            "--json" => formato.json = true,
            "--" => {
                partes.extend(lista);
                break;
            }
            outro => {
                let codigo = if outro == "--lang" {
                    Some(lista.next().ok_or_else(errado)?)
                } else {
                    outro.strip_prefix("--lang=").map(str::to_owned)
                };
                if let Some(codigo) = codigo {
                    idioma = idioma::ler(&codigo).ok_or_else(errado)?;
                } else if outro
                    .strip_prefix("--")
                    .is_some_and(|nome| nome.starts_with(|c: char| c.is_ascii_alphabetic()))
                {
                    // Com um traço só é uma conta, como `-ln(2)`.
                    return Err(errado());
                } else {
                    partes.push(argumento);
                }
            }
        }
    }
    Ok(Pedido {
        idioma,
        texto: (!partes.is_empty()).then(|| partes.join(" ")),
        formato,
    })
}

fn main() -> ExitCode {
    let pedido = match argumentos(std::env::args().skip(1)) {
        Ok(pedido) => pedido,
        Err((texto, false)) => {
            println!("{texto}");
            return ExitCode::SUCCESS;
        }
        Err((texto, true)) => {
            eprintln!("{texto}");
            return ExitCode::from(2);
        }
    };
    idioma::usar(pedido.idioma);
    let (saida, erros) = (&mut stdout(), &mut io::stderr());
    let fim = if let Some(texto) = &pedido.texto {
        direto::uma(texto, pedido.formato, saida, erros)
    } else if !io::stdin().is_terminal() {
        direto::varias(io::stdin().lock(), pedido.formato, saida, erros)
    } else if pedido.formato != Formato::default() {
        eprintln!("{USO}");
        return ExitCode::from(2);
    } else {
        abre().map(|()| true)
    };
    match fim {
        Ok(true) => ExitCode::SUCCESS,
        // Quem lia parou de ler, como em `termical … | head -1`.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("termical: {e}");
            ExitCode::FAILURE
        }
    }
}

fn abre() -> io::Result<()> {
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
    // Antes de ligar o mouse, para só as respostas do terminal chegarem. Sem
    // elas, a calculadora abre igual, escura e com o nome no lugar da logo. Com
    // as cores do próprio terminal, o tema já é o dele.
    let mut protocolo = None;
    if calculadora.todas_as_cores {
        let resposta = consulta::pergunta().unwrap_or_default();
        protocolo = imagem::protocolo(resposta.sixel);
        calculadora.estado.escuro = Some(resposta.claro != Some(true));
    }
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

/// Pela sequência OSC 52, que o terminal obedece mesmo através de SSH.
fn copia(saida: &mut impl Write, texto: &str) -> io::Result<()> {
    write!(
        saida,
        "\x1b]52;c;{}\x1b\\",
        imagem::base64(texto.as_bytes())
    )?;
    saida.flush()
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
        if let Some(texto) = c.copiar.take() {
            copia(&mut stdout().lock(), &texto)?;
        }
        // Espera parado: sem tecla nem mouse, não gasta processador.
        loop {
            let evento = event::read()?;
            if consulta::descarta(&evento)? {
                continue;
            }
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
