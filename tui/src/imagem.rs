//! A logo da MorrisonKühlsen como imagem, no protocolo gráfico do kitty, que o
//! Ghostty e o WezTerm também entendem.
//! Fonte: <https://sw.kovidgoyal.net/kitty/graphics-protocol/>

use std::env;
use std::io::{self, Write};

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

/// O terminal diz ser um dos que mostram imagem. Dentro do tmux não chega.
pub fn sabe_mostrar() -> bool {
    let tem = |nome: &str, partes: &[&str]| {
        env::var(nome).is_ok_and(|v| partes.iter().any(|p| v.to_lowercase().contains(p)))
    };
    env::var_os("TMUX").is_none()
        && (tem("TERM", &["kitty", "ghostty"]) || tem("TERM_PROGRAM", &["ghostty", "wezterm"]))
}

/// Onde e com que cor a logo está agora no terminal.
#[derive(Default)]
pub struct Imagem {
    posta: Option<(Rect, [u8; 3])>,
}

impl Imagem {
    /// O terminal apagou a tela, e a imagem com ela.
    pub fn esquece(&mut self) {
        self.posta = None;
    }

    /// Deixa a logo em `onde`, ou a tira. Só escreve se algo mudou.
    pub fn atualiza(
        &mut self,
        saida: &mut impl Write,
        onde: Option<Rect>,
        cor: [u8; 3],
    ) -> io::Result<()> {
        let nova = onde.map(|r| (r, cor));
        if nova == self.posta {
            return Ok(());
        }
        apaga(saida)?;
        if let Some((r, cor)) = nova {
            poe(saida, r, cor)?;
        }
        self.posta = nova;
        saida.flush()
    }
}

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

    #[test]
    fn so_escreve_quando_muda() {
        assert_eq!(COBERTURA.len(), LARGURA * ALTURA);
        let mut imagem = Imagem::default();
        let mut manda = |onde, cor| {
            let mut saida = Vec::new();
            imagem.atualiza(&mut saida, onde, cor).unwrap();
            String::from_utf8(saida).unwrap()
        };
        let onde = Some(Rect::new(2, 1, 18, 3));
        let primeira = manda(onde, [1, 2, 3]);
        assert!(primeira.contains("\x1b[2;3H") && primeira.contains("c=18"));
        assert!(primeira.contains("m=0"));
        assert_eq!(manda(onde, [1, 2, 3]), "");
        assert!(manda(onde, [3, 2, 1]).contains("a=T"));
        let tira = manda(None, [3, 2, 1]);
        assert!(tira.contains("a=d") && !tira.contains("a=T"));
        assert_eq!(manda(None, [3, 2, 1]), "");
    }
}
