//! O que se pergunta ao terminal antes de desenhar: a cor do fundo e se ele
//! mostra Sixel.
//!
//! A pergunta sobre a cor vai primeiro e a dos atributos por último. Quase todo
//! terminal responde a segunda, e na ordem: quando ela chega, a primeira já veio
//! ou não vem mais, e não é preciso esperar.
//! Fonte: <https://invisible-island.net/xterm/ctlseqs/ctlseqs.html>, OSC 11 e DA1.

use std::io::{self, Write};
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::crossterm::terminal::supports_keyboard_enhancement;

/// Quanto esperar um terminal que não responde nada.
const ESPERA: Duration = Duration::from_millis(300);
/// Entre um pedaço e outro da mesma resposta.
const INTERVALO: Duration = Duration::from_millis(30);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Resposta {
    pub sixel: bool,
    /// `None` quando o terminal não diz a cor do fundo.
    pub claro: Option<bool>,
}

/// Pede o terminal já em modo cru.
pub fn pergunta() -> io::Result<Resposta> {
    let mut saida = io::stdout();
    write!(saida, "\x1b]11;?\x1b\\")?;
    saida.flush()?;
    let texto = if cfg!(windows) {
        write!(saida, "\x1b[c")?;
        saida.flush()?;
        ouve(Instant::now() + ESPERA, |texto, c| {
            c == 'c' && texto.contains('?')
        })?
    } else {
        // Fora do Windows o crossterm fica com a resposta dos atributos, e só esta
        // função espera por ela. O que veio antes continua na fila.
        let _ = supports_keyboard_enhancement();
        ouve(Instant::now(), |_, _| false)?
    };
    Ok(Resposta {
        sixel: tem_sixel(&texto),
        claro: fundo_claro(&texto),
    })
}

/// Resposta que chegou depois da hora: começa com um colchete, que a calculadora
/// não usa. Lê até o fim dela, para não virar texto digitado.
pub fn descarta(evento: &Event) -> io::Result<bool> {
    let Some(abre @ ('[' | ']')) = letra(evento) else {
        return Ok(false);
    };
    while event::poll(INTERVALO)? {
        if letra(&event::read()?).is_some_and(|c| acaba(abre, c)) {
            break;
        }
    }
    Ok(true)
}

fn acaba(abre: char, c: char) -> bool {
    match abre {
        ']' => matches!(c, '\\' | '\x07'),
        _ => c.is_ascii_alphabetic(),
    }
}

/// A resposta chega como se fosse digitada.
fn ouve(fim: Instant, acabou: impl Fn(&str, char) -> bool) -> io::Result<String> {
    let mut texto = String::new();
    while event::poll(fim.saturating_duration_since(Instant::now()))? {
        if let Some(c) = letra(&event::read()?) {
            texto.push(c);
            if acabou(&texto, c) {
                break;
            }
        }
    }
    Ok(texto)
}

fn letra(evento: &Event) -> Option<char> {
    match evento {
        Event::Key(tecla) if tecla.kind != KeyEventKind::Release => match tecla.code {
            // O sinal que encerra a resposta em alguns terminais.
            KeyCode::Char('g') if tecla.modifiers == KeyModifiers::CONTROL => Some('\x07'),
            KeyCode::Char(c) => Some(c),
            _ => None,
        },
        _ => None,
    }
}

/// A resposta é `[?61;4;…c`: o primeiro número é a classe do terminal, e o 4
/// entre os outros quer dizer Sixel.
fn tem_sixel(texto: &str) -> bool {
    texto
        .split_once('?')
        .and_then(|(_, r)| r.strip_suffix('c'))
        .is_some_and(|r| r.split(';').skip(1).any(|n| n == "4"))
}

/// A resposta é `]11;rgb:1e1e/1e1e/2e2e`, com 1 a 4 algarismos por cor.
fn fundo_claro(texto: &str) -> Option<bool> {
    let (_, cor) = texto.split_once("]11;rgb")?;
    // Alguns respondem `rgba:`, com a transparência no fim.
    let cor = cor.strip_prefix('a').unwrap_or(cor).strip_prefix(':')?;
    let mut partes = cor.split('/').map(|parte| {
        let fim = parte
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(parte.len());
        let numero = parte[..fim.min(4)].to_owned();
        let maximo = 16_u32.pow(numero.len() as u32) - 1;
        let valor = u32::from_str_radix(&numero, 16).ok()?;
        Some(f64::from(valor) / f64::from(maximo))
    });
    let (r, g, b) = (partes.next()??, partes.next()??, partes.next()??);
    // Brilho percebido, com os pesos da recomendação ITU-R BT.601.
    Some(0.299 * r + 0.587 * g + 0.114 * b > 0.5)
}

#[cfg(test)]
mod testes {
    use super::*;
    use ratatui::crossterm::event::KeyEvent;

    #[test]
    fn sixel_na_resposta_do_terminal() {
        assert!(tem_sixel("[?61;4;6;7;14;21;22;23;24;28;32;42c"));
        assert!(tem_sixel("]11;rgb:0c0c/0c0c/0c0c\\[?61;4c"));
        assert!(!tem_sixel("[?61;6;7;14;21;22;23;24;28;32;42c"));
        assert!(!tem_sixel("[?4;6c"));
        assert!(!tem_sixel("[?61;4"));
        assert!(!tem_sixel(""));
    }

    #[test]
    fn claro_ou_escuro_pela_cor_do_fundo() {
        for (texto, esperado) in [
            ("]11;rgb:0c0c/0c0c/0c0c\\[?61;4c", Some(false)),
            ("]11;rgb:ffff/ffff/ffff\x07", Some(true)),
            ("]11;rgb:EF/F1/F5\\", Some(true)),
            ("]11;rgba:1e1e/1e1e/2e2e/ffff\\", Some(false)),
            ("]11;rgb:0000/ffff/0000\\", Some(true)),
            ("]11;rgb:0000/0000/ffff\\", Some(false)),
            ("[?61;4c", None),
            ("]11;rgb:\\", None),
            ("]11;rgb:ff/ff", None),
            ("]11;rgb:zz/ff/ff", None),
            ("", None),
        ] {
            assert_eq!(fundo_claro(texto), esperado, "{texto:?}");
        }
    }

    #[test]
    fn so_colchete_comeca_resposta() {
        let tecla = |c, m| Event::Key(KeyEvent::new(KeyCode::Char(c), m));
        for c in ['5', '(', 'c'] {
            assert!(!descarta(&tecla(c, KeyModifiers::NONE)).unwrap());
        }
        assert!(!descarta(&Event::Resize(1, 1)).unwrap());
        assert_eq!(letra(&tecla('g', KeyModifiers::CONTROL)), Some('\x07'));
        // Fora do Windows o ESC que abre a resposta vira Alt.
        assert_eq!(letra(&tecla(']', KeyModifiers::ALT)), Some(']'));
        assert!(acaba(']', '\\') && acaba(']', '\x07') && !acaba(']', 'c'));
        assert!(acaba('[', 'c') && !acaba('[', '4'));
    }
}
