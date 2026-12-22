//! O programa inteiro num terminal falso, com teclado e mouse simulados.

use comum::estado::{Aba, Comando, Estado, em_texto};
use comum::idioma::{self, Idioma};
use nucleo::modo::modos;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::tela::{largura, quebra};
use crate::{Alvo, Foco, Terminal};

struct Tela {
    c: Terminal,
    t: ratatui::Terminal<TestBackend>,
}

impl Tela {
    fn nova(colunas: u16, linhas: u16) -> Self {
        let c = Terminal::novo(Estado::novo(modos()).unwrap(), true);
        let t = ratatui::Terminal::new(TestBackend::new(colunas, linhas)).unwrap();
        let mut tela = Self { c, t };
        tela.desenha();
        tela
    }

    fn desenha(&mut self) {
        self.t.draw(|q| self.c.desenha(q)).unwrap();
    }

    fn evento(&mut self, e: &Event) {
        self.c.evento(e);
        self.desenha();
    }

    fn com(&mut self, code: KeyCode, m: KeyModifiers) {
        self.evento(&Event::Key(KeyEvent::new(code, m)));
    }

    fn tecla(&mut self, code: KeyCode) {
        self.com(code, KeyModifiers::NONE);
    }

    fn digita(&mut self, texto: &str) {
        for c in texto.chars() {
            self.tecla(KeyCode::Char(c));
        }
    }

    fn linhas(&self) -> Vec<String> {
        let buf = self.t.backend().buffer();
        buf.content
            .chunks(buf.area.width.into())
            .map(|l| l.iter().map(ratatui::buffer::Cell::symbol).collect())
            .collect()
    }

    fn mostra(&self, texto: &str) -> bool {
        self.linhas().iter().any(|l| l.contains(texto))
    }

    fn exige(&self, texto: &str) {
        assert!(
            self.mostra(texto),
            "falta {texto:?}\n{}",
            self.linhas().join("\n")
        );
    }

    fn clica(&mut self, texto: &str) {
        let linhas = self.linhas();
        let achado = linhas.iter().enumerate().find_map(|(y, l)| {
            let antes = &l[..l.find(texto)?];
            Some((largura(antes) as u16, y as u16))
        });
        let (column, row) = achado.unwrap_or_else(|| panic!("{texto:?} não está na tela"));
        self.evento(&Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        }));
    }

    fn modo(&mut self, id: &str) {
        let i = self.c.estado.modos().iter().position(|m| m.id() == id);
        self.tecla(KeyCode::F(2));
        for _ in 0..9 {
            self.tecla(KeyCode::Up);
        }
        for _ in 0..i.unwrap() {
            self.tecla(KeyCode::Down);
        }
        self.tecla(KeyCode::Enter);
        assert_eq!(self.c.estado.modo().id(), id);
    }

    fn resultado(&self) -> String {
        em_texto(&self.c.estado.resultado().as_ref().unwrap().resultado)
    }
}

/// Vai à função pelas setas, como a pessoa faria.
fn escolhe(t: &mut Tela, id: &str) {
    let teclas = t.c.estado.modo().teclas();
    let funcoes = t.c.funcoes();
    let alvo = funcoes.iter().position(|i| teclas[*i].id == id).unwrap();
    t.tecla(KeyCode::Down);
    for _ in 0..funcoes.len() {
        t.tecla(KeyCode::Left);
    }
    for _ in 0..alvo {
        t.tecla(KeyCode::Right);
    }
    assert_eq!(t.c.foco, Foco::Funcoes(alvo));
    t.tecla(KeyCode::Enter);
    assert_eq!(t.c.foco, Foco::Campos);
}

fn id_com_rotulo(t: &Tela, rotulo: &str) -> &'static str {
    let teclas = t.c.estado.modo().teclas();
    teclas.iter().find(|x| x.rotulo == rotulo).unwrap().id
}

#[test]
fn combinacao_so_com_o_teclado() {
    let mut t = Tela::nova(100, 30);
    let id = id_com_rotulo(&t, "C(n;k)");
    escolhe(&mut t, id);
    t.digita("60");
    t.tecla(KeyCode::Tab);
    t.digita("6");
    t.exige("50.063.860");
    t.exige("Passo a passo");
    t.tecla(KeyCode::Enter);
    assert_eq!(t.c.estado.aba, Aba::Historico);
    assert_eq!(t.c.estado.historico().len(), 1);
}

#[test]
fn combinacao_so_com_o_mouse_e_volta_pelo_historico() {
    let mut t = Tela::nova(100, 30);
    t.clica("C(n;k)");
    t.clica("n  ");
    t.digita("60");
    t.clica("k  ");
    t.digita("6");
    assert_eq!(t.resultado(), "50.063.860");
    t.tecla(KeyCode::Enter);
    t.digita("7");
    assert_ne!(t.resultado(), "50.063.860");
    t.clica("50.063.860");
    assert_eq!(t.resultado(), "50.063.860");
    // E pelo teclado.
    t.digita("7");
    t.tecla(KeyCode::F(4));
    assert_eq!(t.c.foco, Foco::Historico(0));
    t.tecla(KeyCode::Enter);
    assert_eq!(t.resultado(), "50.063.860");
    t.tecla(KeyCode::F(4));
    t.tecla(KeyCode::Delete);
    assert!(t.c.estado.historico().is_empty());
}

/// C(60;6) inteiro no teclado da tela, em terminal largo, estreito e baixo.
#[test]
fn combinacao_so_com_o_teclado_da_tela() {
    for (colunas, linhas) in [(100, 30), (80, 24), (40, 40), (38, 20)] {
        let mut t = Tela::nova(colunas, linhas);
        t.clica("C(n;k)");
        for comando in [
            Comando::Digita('6'),
            Comando::Digita('0'),
            Comando::ProximoCampo,
            Comando::Digita('9'),
            Comando::Apaga,
            Comando::Digita('6'),
            Comando::Iguala,
        ] {
            let alvos = &t.c.alvos;
            let achado = alvos.iter().find(|(_, a)| *a == Alvo::Comando(comando));
            let (onde, _) = achado.unwrap_or_else(|| panic!("{comando:?} em {colunas}×{linhas}"));
            // O canto de baixo da tecla também vale.
            let (column, row) = (onde.right() - 1, onde.bottom() - 1);
            t.evento(&Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column,
                row,
                modifiers: KeyModifiers::NONE,
            }));
        }
        assert_eq!(t.resultado(), "50.063.860");
        assert_eq!(t.c.estado.historico().len(), 1);
    }
}

#[test]
fn fatorial_de_mil_cabe_em_qualquer_terminal() {
    for (colunas, linhas) in [(100, 30), (80, 24), (40, 40), (34, 14), (220, 60)] {
        let mut t = Tela::nova(colunas, linhas);
        let id = id_com_rotulo(&t, "n!");
        escolhe(&mut t, id);
        t.digita("1000");
        t.exige("4,02387");
        for _ in 0..200 {
            t.tecla(KeyCode::PageDown);
        }
        t.tecla(KeyCode::PageUp);
    }
}

#[test]
fn expressao_com_funcoes_ans_e_memoria() {
    let mut t = Tela::nova(100, 30);
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("C(5;2)*C(4;1)/C(9;3)");
    t.exige("C(5;2)×C(4;1)÷C(9;3)");
    assert_eq!(t.resultado(), "0,4761904762");
    // O que se digita direto não ocupa lugar nas funções.
    assert!(
        !t.c.funcoes()
            .iter()
            .any(|i| t.c.estado.modo().teclas()[*i].id == "mais")
    );
    t.tecla(KeyCode::Delete);
    escolhe(&mut t, "phi");
    t.digita("0)");
    assert_eq!(t.resultado(), "0,5");
    t.tecla(KeyCode::Enter);
    t.tecla(KeyCode::F(6));
    t.exige("M 0,5");
    t.tecla(KeyCode::Delete);
    t.digita("Ans+");
    t.tecla(KeyCode::F(7));
    assert_eq!(t.resultado(), "1");
}

#[test]
fn erro_aparece_e_colar_funciona() {
    let mut t = Tela::nova(100, 30);
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.evento(&Event::Paste("1/0\n".to_owned()));
    t.exige("dividir por zero");
    t.exige("—");
    t.tecla(KeyCode::Enter);
    assert!(t.c.estado.historico().is_empty());
}

#[test]
fn atalhos_de_sair_e_tema() {
    let mut t = Tela::nova(100, 30);
    let fundo = |t: &Tela| t.t.backend().buffer().content[0].bg;
    let antes = fundo(&t);
    t.tecla(KeyCode::F(3));
    assert_ne!(antes, fundo(&t));
    t.com(KeyCode::Char('x'), KeyModifiers::CONTROL);
    assert!(!t.c.sair);
    t.com(KeyCode::Char('q'), KeyModifiers::CONTROL);
    assert!(t.c.sair);
}

#[test]
fn terminal_pequeno_abre_o_painel_no_lugar() {
    let mut t = Tela::nova(40, 15);
    assert!(!t.c.painel_cabe && !t.mostra("Passo a passo"));
    t.tecla(KeyCode::F(4));
    t.exige("Passo a passo");
    t.tecla(KeyCode::Esc);
    assert!(!t.mostra("Passo a passo"));
    Tela::nova(20, 5).exige("Aumente o");
}

/// Nenhum tamanho e nenhuma sequência de teclas quebram o programa.
#[test]
fn qualquer_tamanho_e_qualquer_tecla() {
    let teclas = [
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Enter,
        KeyCode::Esc,
        KeyCode::Tab,
        KeyCode::BackTab,
        KeyCode::Backspace,
        KeyCode::Delete,
        KeyCode::PageDown,
        KeyCode::PageUp,
        KeyCode::F(2),
        KeyCode::F(3),
        KeyCode::F(4),
        KeyCode::F(5),
        KeyCode::F(6),
        KeyCode::F(7),
        KeyCode::Char('7'),
        KeyCode::Char('0'),
        KeyCode::Char('('),
        KeyCode::Char(','),
        KeyCode::Char('é'),
        KeyCode::Char('='),
    ];
    let mut semente = 20_261_222_u64;
    let mut sorteia = |n: usize| {
        semente ^= semente << 13;
        semente ^= semente >> 7;
        semente ^= semente << 17;
        (semente % n as u64) as usize
    };
    for _ in 0..150 {
        let (colunas, linhas) = (1 + sorteia(130) as u16, 1 + sorteia(45) as u16);
        let mut t = Tela::nova(colunas, linhas);
        for _ in 0..60 {
            t.tecla(teclas[sorteia(teclas.len())]);
            let (column, row) = (
                sorteia(colunas.into()) as u16,
                sorteia(linhas.into()) as u16,
            );
            if sorteia(4) == 0 {
                t.evento(&Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column,
                    row,
                    modifiers: KeyModifiers::NONE,
                }));
            }
        }
    }
}

#[test]
fn quebra_nao_perde_nem_estoura() {
    let texto = "uma palavra 402.387.260.077.093.773.543.702.433.923 e fim";
    for maximo in 1..70 {
        let linhas = quebra(texto, maximo);
        assert!(
            linhas.iter().all(|l| largura(l) <= maximo),
            "{maximo}: {linhas:?}"
        );
        let junta = |s: &str| s.replace(' ', "");
        assert_eq!(junta(&linhas.concat()), junta(texto), "{maximo}");
    }
}

/// A logo tem lugar onde cabe e sai quando a conta precisa dele, o menu abre ou
/// o terminal não mostra imagem; aí, e só aí, o nome aparece no título.
#[test]
fn logo_no_visor_ou_nome_no_titulo() {
    let confere = |t: &Tela, com_logo: bool| {
        assert_eq!(t.c.logo.is_some(), com_logo, "{}", t.linhas().join("\n"));
        assert_ne!(t.mostra("MorrisonKühlsen"), com_logo);
        if let Some(r) = t.c.logo {
            for l in &t.linhas()[r.y.into()..r.bottom().into()] {
                let baixo: String = l.chars().skip(r.x.into()).take(r.width.into()).collect();
                assert_eq!(baixo.trim(), "", "a logo cobriria texto");
            }
        }
    };
    for (colunas, linhas) in [(110, 32), (80, 24), (40, 40)] {
        let mut t = Tela::nova(colunas, linhas);
        confere(&t, false);
        t.c.imagens = true;
        t.desenha();
        confere(&t, true);
        t.tecla(KeyCode::F(2));
        assert!(t.c.logo.is_none());
        t.tecla(KeyCode::Esc);
        t.modo("expr");
        confere(&t, t.c.logo.is_some());
        t.tecla(KeyCode::Delete);
        t.digita(&"12345678+".repeat(6));
        t.digita("1");
        confere(&t, t.c.logo.is_some());
    }
    let mut t = Tela::nova(34, 14);
    t.c.imagens = true;
    t.digita("20");
    confere(&t, false);
}

#[test]
fn versao_em_ingles() {
    idioma::usar(Idioma::Ingles);
    let mut t = Tela::nova(120, 32);
    for texto in [
        "Counting",
        "Step by step",
        "Exact result",
        "functions",
        "history",
    ] {
        t.exige(texto);
    }
    escolhe(&mut t, "comb");
    t.digita("60");
    t.tecla(KeyCode::Tab);
    t.digita("6");
    t.exige("50,063,860");
    t.exige("C(60, 6)");
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("C(5,2)*1.5");
    assert_eq!(t.resultado(), "15");
    t.tecla(KeyCode::Delete);
    t.clica("9 ");
    let decimal = Alvo::Comando(Comando::Digita('.'));
    assert!(t.c.alvos.iter().any(|(_, a)| *a == decimal));
    t.digita(".5");
    assert_eq!(t.resultado(), "9.5");
    t.tecla(KeyCode::F(4));
    t.exige("Press Enter to save");
}

#[test]
fn argumentos_da_linha_de_comando() {
    let le = |lista: &[&str]| crate::argumentos(lista.iter().map(|s| (*s).to_owned()));
    let idioma = |lista: &[&str]| le(lista).unwrap().idioma;
    assert_eq!(idioma(&["--lang", "pt"]), Idioma::Portugues);
    assert_eq!(idioma(&["--lang=en"]), Idioma::Ingles);
    assert!(!le(&["--version"]).unwrap_err().1);
    assert!(!le(&["--help"]).unwrap_err().1);
    for errado in [
        &["--lang"][..],
        &["--lang", "xx"],
        &["--lang=xx"],
        &["--step"],
    ] {
        assert!(le(errado).unwrap_err().1);
    }
    assert_eq!(le(&[]).unwrap().texto, None);
    for (lista, texto) in [
        (&["C(52,5)"][..], "C(52,5)"),
        (&["-1+2"], "-1+2"),
        (&["-ln(2)"], "-ln(2)"),
        (&["--5"], "--5"),
        (&["5", "-", "3"], "5 - 3"),
        (&["--", "--steps"], "--steps"),
        (&["1+1", "--lang", "pt"], "1+1"),
    ] {
        assert_eq!(le(lista).unwrap().texto.as_deref(), Some(texto));
    }
    let formato = le(&["--json", "--steps", "1"]).unwrap().formato;
    assert!(formato.json && formato.passos);
}

#[test]
fn f8_copia_o_resultado_e_depois_a_conta() {
    let mut t = Tela::nova(120, 32);
    escolhe(&mut t, "comb");
    t.digita("60");
    t.tecla(KeyCode::Tab);
    t.digita("6");
    t.exige("F8 copia");
    let copia = |t: &mut Tela| {
        t.tecla(KeyCode::F(8));
        t.c.copiar.take()
    };
    let resultado = t.resultado();
    let conta = format!("C(60; 6) = {resultado}");
    assert_eq!(copia(&mut t), Some(resultado.clone()));
    t.exige("Resultado copiado");
    assert_eq!(copia(&mut t), Some(conta));
    t.exige("Conta e resultado copiados");
    assert_eq!(copia(&mut t), Some(resultado));
    // Qualquer mudança tira o aviso e recomeça pelo resultado.
    t.digita("7");
    t.exige("F8 copia");
    assert_eq!(copia(&mut t), Some(t.resultado()));
    // O menos do visor não é o do teclado; no texto copiado, é.
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("1-3");
    assert_eq!(copia(&mut t).as_deref(), Some("-2"));
    assert_eq!(copia(&mut t).as_deref(), Some("1-3 = -2"));
    // Sem resultado, não há o que copiar.
    t.digita("+");
    assert_eq!(copia(&mut t), None);
    assert!(!t.mostra("copiado"));

    let mut saida = Vec::new();
    crate::copia(&mut saida, "foobar").unwrap();
    assert_eq!(saida, b"\x1b]52;c;Zm9vYmFy\x1b\\");
}

#[test]
fn nomes_digitados_viram_simbolos() {
    let mut t = Tela::nova(120, 32);
    t.modo("expr");
    t.tecla(KeyCode::Delete);
    t.digita("sqrt(4)+phi(0)+0*pi");
    t.exige("√(4)+Φ(0)+0×π");
    assert_eq!(t.resultado(), "2,5");
    t.tecla(KeyCode::Delete);
    t.digita("P(5;2)");
    assert_eq!(t.resultado(), "20");
}
