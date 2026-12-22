//! A logo da MorrisonKühlsen como imagem: no protocolo gráfico do kitty, que o
//! Ghostty e o WezTerm também entendem, ou em Sixel, no Windows Terminal.
//! Fontes: <https://sw.kovidgoyal.net/kitty/graphics-protocol/> e
//! <https://vt100.net/docs/vt3xx-gp/chapter14.html>

use std::env;
use std::io::{self, Write};
use std::time::{Duration, Instant};

use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::Rect;

/// Quanto cada ponto é coberto, de 0 a 255, linha por linha. Sai da logo
/// oficial; sem cor, para receber a do tema, e sem compressão, para não pedir
/// uma dependência só para ler um arquivo.
const COBERTURA: &[u8] = include_bytes!("../marca/logo-448x152.cinza");
const LARGURA: usize = 448;
const ALTURA: usize = 152;
/// Nome da imagem no terminal; o valor só não pode repetir o de outra.
const ID: u32 = 7_741;
/// Máximo de base64 por comando, segundo o protocolo.
const PEDACO: usize = 4096;

/// Tamanho em Sixel. O Windows Terminal conta 10×20 pontos por célula, seja qual
/// for a fonte, e estica o resultado: 60 pontos são as 3 linhas da logo.
const LARGURA_SIXEL: usize = 176;
const ALTURA_SIXEL: usize = 60;
/// Tons entre o fundo e a cor da logo, para a borda sair lisa.
const TONS: usize = 15;
/// Quanto esperar o terminal dizer o que sabe fazer.
const ESPERA: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocolo {
    Kitty,
    Sixel,
}

/// Como este terminal mostra imagem, se mostra. Pede o terminal já em modo cru.
pub fn protocolo() -> io::Result<Option<Protocolo>> {
    if fala_kitty() {
        return Ok(Some(Protocolo::Kitty));
    }
    // Fora do Windows o crossterm guarda a resposta para si.
    let sixel = cfg!(windows) && no_windows_terminal() && responde_sixel()?;
    Ok(sixel.then_some(Protocolo::Sixel))
}

/// O VS Code aberto de dentro do Windows Terminal herda a variável dele.
pub fn no_windows_terminal() -> bool {
    env::var_os("WT_SESSION").is_some() && env::var_os("TERM_PROGRAM").is_none()
}

/// Pergunta ao terminal: as versões antes da 1.22 não têm Sixel. A resposta
/// chega como se fosse digitada.
fn responde_sixel() -> io::Result<bool> {
    let mut saida = io::stdout();
    write!(saida, "\x1b[c")?;
    saida.flush()?;
    let fim = Instant::now() + ESPERA;
    let mut resposta = String::new();
    while event::poll(fim.saturating_duration_since(Instant::now()))? {
        if let Event::Key(tecla) = event::read()?
            && tecla.kind != KeyEventKind::Release
            && let KeyCode::Char(c) = tecla.code
        {
            resposta.push(c);
            if c == 'c' {
                break;
            }
        }
    }
    Ok(tem_sixel(&resposta))
}

/// A resposta é `[?61;4;…c`: o primeiro número é a classe do terminal, e o 4
/// entre os outros quer dizer Sixel.
fn tem_sixel(resposta: &str) -> bool {
    resposta
        .split_once('?')
        .and_then(|(_, r)| r.strip_suffix('c'))
        .is_some_and(|r| r.split(';').skip(1).any(|n| n == "4"))
}

/// O terminal diz ser um dos que falam o do kitty. Dentro do tmux não chega.
fn fala_kitty() -> bool {
    let tem = |nome: &str, partes: &[&str]| {
        env::var(nome).is_ok_and(|v| partes.iter().any(|p| v.to_lowercase().contains(p)))
    };
    env::var_os("TMUX").is_none()
        && (tem("TERM", &["kitty", "ghostty"]) || tem("TERM_PROGRAM", &["ghostty", "wezterm"]))
}

/// A da logo e a do fundo, com que a borda se mistura em Sixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tinta {
    pub logo: [u8; 3],
    pub fundo: [u8; 3],
}

/// Onde e com que cor a logo está agora no terminal.
pub struct Imagem {
    protocolo: Protocolo,
    posta: Option<(Rect, Tinta)>,
}

impl Imagem {
    pub const fn nova(protocolo: Protocolo) -> Self {
        Self {
            protocolo,
            posta: None,
        }
    }

    /// O terminal apagou a tela, e a imagem com ela.
    pub fn esquece(&mut self) {
        self.posta = None;
    }

    /// Deixa a logo em `onde`, ou a tira. Só escreve se algo mudou. `tela` é o
    /// texto que acabou de ser desenhado.
    pub fn atualiza(
        &mut self,
        saida: &mut impl Write,
        tela: &Buffer,
        onde: Option<Rect>,
        tinta: Tinta,
    ) -> io::Result<()> {
        let nova = onde.map(|r| (r, tinta));
        if nova == self.posta {
            return Ok(());
        }
        match self.protocolo {
            Protocolo::Kitty => apaga(saida)?,
            Protocolo::Sixel => {
                if let Some((r, _)) = self.posta {
                    reescreve(saida, tela, r)?;
                }
            }
        }
        if let Some((r, tinta)) = nova {
            match self.protocolo {
                Protocolo::Kitty => poe(saida, r, tinta.logo)?,
                Protocolo::Sixel => poe_sixel(saida, r, tinta)?,
            }
        }
        self.posta = nova;
        saida.flush()
    }
}

/// Só para o kitty: em Sixel a imagem mora nas células e some com a tela.
pub fn apaga(saida: &mut impl Write) -> io::Result<()> {
    write!(saida, "\x1b_Ga=d,d=I,i={ID},q=2\x1b\\")
}

/// Só a largura vai em colunas: a altura o terminal calcula, sem deformar.
fn poe(saida: &mut impl Write, onde: Rect, [r, g, b]: [u8; 3]) -> io::Result<()> {
    let pontos: Vec<u8> = COBERTURA.iter().flat_map(|a| [r, g, b, *a]).collect();
    let texto = base64(&pontos);
    // Guarda o cursor, vai ao lugar (que conta de 1) e volta no fim.
    write!(saida, "\x1b7\x1b[{};{}H", onde.y + 1, onde.x + 1)?;
    let pedacos = texto.as_bytes().chunks(PEDACO);
    let ultimo = pedacos.len() - 1;
    for (i, pedaco) in pedacos.enumerate() {
        let mais = u8::from(i < ultimo);
        if i == 0 {
            // q=2: sem resposta, que chegaria como se fosse tecla.
            write!(
                saida,
                "\x1b_Ga=T,f=32,s={LARGURA},v={ALTURA},i={ID},c={},C=1,q=2,m={mais};",
                onde.width
            )?;
        } else {
            write!(saida, "\x1b_Gm={mais},q=2;")?;
        }
        saida.write_all(pedaco)?;
        write!(saida, "\x1b\\")?;
    }
    write!(saida, "\x1b8")
}

/// Em Sixel a imagem só sai de uma célula quando se escreve nela, e o ratatui não
/// reescreve o que não mudou.
fn reescreve(saida: &mut impl Write, tela: &Buffer, onde: Rect) -> io::Result<()> {
    write!(saida, "\x1b7")?;
    let lugares = onde.intersection(tela.area).positions();
    let celulas = lugares.filter_map(|p| tela.cell(p).map(|c| (p.x, p.y, c)));
    CrosstermBackend::new(&mut *saida).draw(celulas)?;
    write!(saida, "\x1b8")
}

/// Cada sinal vale 6 pontos em pé, e cada tom passa uma vez por faixa.
fn poe_sixel(saida: &mut impl Write, onde: Rect, tinta: Tinta) -> io::Result<()> {
    let tons = tons_reduzidos();
    write!(saida, "\x1b7\x1b[{};{}H", onde.y + 1, onde.x + 1)?;
    // O 1 deixa como está o ponto que nenhum tom pinta.
    write!(saida, "\x1bP0;1q\"1;1;{LARGURA_SIXEL};{ALTURA_SIXEL}")?;
    for tom in 1..=TONS {
        write!(saida, "#{tom};2")?;
        for (logo, fundo) in tinta.logo.into_iter().zip(tinta.fundo) {
            // As cores do Sixel vão de 0 a 100.
            let mistura = usize::from(logo) * tom + usize::from(fundo) * (TONS - tom);
            let maximo = 255 * TONS;
            write!(saida, ";{}", (mistura * 100 + maximo / 2) / maximo)?;
        }
    }
    for faixa in tons.chunks(LARGURA_SIXEL * 6) {
        for tom in (1..=TONS).filter(|t| faixa.contains(t)) {
            write!(saida, "#{tom}")?;
            let sinais: Vec<u8> = (0..LARGURA_SIXEL)
                .map(|x| {
                    let coluna = faixa.iter().skip(x).step_by(LARGURA_SIXEL);
                    let pontos = coluna.enumerate().filter(|(_, t)| **t == tom);
                    b'?' + pontos.map(|(y, _)| 1 << y).sum::<u8>()
                })
                .collect();
            for iguais in sinais.chunk_by(|a, b| a == b) {
                write!(saida, "!{}{}", iguais.len(), char::from(iguais[0]))?;
            }
            write!(saida, "$")?;
        }
        write!(saida, "-")?;
    }
    write!(saida, "\x1b\\\x1b8")
}

/// A logo no tamanho do Sixel: cada ponto é a média dos que ele cobre.
fn tons_reduzidos() -> Vec<usize> {
    let cobre = |i: usize, de: usize, para: usize| i * de / para..((i + 1) * de).div_ceil(para);
    let mut tons = Vec::with_capacity(LARGURA_SIXEL * ALTURA_SIXEL);
    for y in 0..ALTURA_SIXEL {
        for x in 0..LARGURA_SIXEL {
            let colunas = cobre(x, LARGURA, LARGURA_SIXEL);
            let linhas = cobre(y, ALTURA, ALTURA_SIXEL);
            let maximo = colunas.len() * linhas.len() * 255;
            let soma: usize = linhas
                .flat_map(|l| &COBERTURA[l * LARGURA + colunas.start..l * LARGURA + colunas.end])
                .map(|a| usize::from(*a))
                .sum();
            tons.push((soma * TONS + maximo / 2) / maximo);
        }
    }
    tons
}

/// RFC 4648, seção 4.
fn base64(bytes: &[u8]) -> String {
    const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut texto = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for trio in bytes.chunks(3) {
        let n = (0..3).fold(0, |n, i| {
            n << 8 | u32::from(trio.get(i).copied().unwrap_or(0))
        });
        for i in 0..4 {
            texto.push(if i <= trio.len() {
                char::from(LETRAS[(n >> (18 - 6 * i) & 63) as usize])
            } else {
                '='
            });
        }
    }
    texto
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn base64_da_rfc() {
        for (de, para) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(de.as_bytes()), para);
        }
    }

    const TINTA: Tinta = Tinta {
        logo: [255, 255, 255],
        fundo: [0, 0, 0],
    };
    const OUTRA: Tinta = Tinta {
        logo: [0, 0, 0],
        fundo: [255, 255, 255],
    };

    #[test]
    fn sixel_na_resposta_do_terminal() {
        assert!(tem_sixel("[?61;4;6;7;14;21;22;23;24;28;32;42c"));
        assert!(!tem_sixel("[?61;6;7;14;21;22;23;24;28;32;42c"));
        assert!(!tem_sixel("[?4;6c"));
        assert!(!tem_sixel("[?61;4"));
        assert!(!tem_sixel(""));
    }

    /// Lê o Sixel de volta e compara com a logo reduzida.
    #[test]
    fn sixel_desenha_a_logo() {
        let mut saida = Vec::new();
        poe_sixel(&mut saida, Rect::new(2, 1, 18, 3), TINTA).unwrap();
        let texto = String::from_utf8(saida).unwrap();
        assert!(texto.starts_with("\x1b7\x1b[2;3H\x1bP0;1q") && texto.ends_with("\x1b\\\x1b8"));
        assert!(texto.contains("#15;2;100;100;100"));
        let dados = &texto[texto.rfind(';').unwrap() + 1..texto.len() - 4];
        let dados = &dados[dados.find('#').unwrap()..];
        let mut lido = vec![0; LARGURA_SIXEL * ALTURA_SIXEL];
        let (mut x, mut y, mut tom) = (0, 0, 0);
        let mut letras = dados.chars().peekable();
        while let Some(c) = letras.next() {
            let mut numero = || {
                let mut n = 0;
                while let Some(d) = letras.peek().and_then(|d| d.to_digit(10)) {
                    n = n * 10 + d as usize;
                    letras.next();
                }
                n
            };
            match c {
                '#' => tom = numero(),
                '$' => x = 0,
                '-' => (x, y) = (0, y + 6),
                '!' => {
                    let vezes = numero();
                    let sinal = letras.next().unwrap() as u8 - b'?';
                    for _ in 0..vezes {
                        for i in (0..6).filter(|i| sinal >> i & 1 == 1) {
                            lido[(y + i) * LARGURA_SIXEL + x] = tom;
                        }
                        x += 1;
                    }
                    assert!(x <= LARGURA_SIXEL);
                }
                outro => panic!("{outro:?} não é Sixel"),
            }
        }
        assert_eq!(y, ALTURA_SIXEL);
        assert!(lido.contains(&TONS));
        assert_eq!(lido, tons_reduzidos());
    }

    /// Ao sair, a logo devolve o texto que está no lugar dela, e só ali.
    #[test]
    fn sixel_sai_reescrevendo_o_texto() {
        let onde = Rect::new(2, 1, 18, 3);
        let mut tela = Buffer::empty(Rect::new(0, 0, 40, 6));
        let mut imagem = Imagem::nova(Protocolo::Sixel);
        let mut manda = |tela: &Buffer, onde, tinta| {
            let mut saida = Vec::new();
            imagem.atualiza(&mut saida, tela, onde, tinta).unwrap();
            String::from_utf8(saida).unwrap()
        };
        assert!(manda(&tela, Some(onde), TINTA).contains("\x1bP"));
        assert_eq!(manda(&tela, Some(onde), TINTA), "");
        assert!(manda(&tela, Some(onde), OUTRA).contains("\x1bP"));
        tela.set_string(3, 2, "menu", ratatui::style::Style::new());
        tela.set_string(0, 5, "fora", ratatui::style::Style::new());
        let tira = manda(&tela, None, OUTRA);
        assert!(tira.contains("menu") && !tira.contains("fora"));
        assert!(!tira.contains("\x1bP") && !tira.contains("\x1b_G"));
        assert_eq!(manda(&tela, None, OUTRA), "");
    }

    #[test]
    fn so_escreve_quando_muda() {
        assert_eq!(COBERTURA.len(), LARGURA * ALTURA);
        let tela = Buffer::empty(Rect::new(0, 0, 40, 6));
        let mut imagem = Imagem::nova(Protocolo::Kitty);
        let mut manda = |onde, tinta| {
            let mut saida = Vec::new();
            imagem.atualiza(&mut saida, &tela, onde, tinta).unwrap();
            String::from_utf8(saida).unwrap()
        };
        let onde = Some(Rect::new(2, 1, 18, 3));
        let primeira = manda(onde, TINTA);
        assert!(primeira.contains("\x1b[2;3H") && primeira.contains("c=18"));
        assert!(primeira.contains("m=0"));
        assert_eq!(manda(onde, TINTA), "");
        assert!(manda(onde, OUTRA).contains("a=T"));
        let tira = manda(None, OUTRA);
        assert!(tira.contains("a=d") && !tira.contains("a=T"));
        assert_eq!(manda(None, OUTRA), "");
    }
}
