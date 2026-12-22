//! Estado puro e a interface inteira sem janela, com teclado e ponteiro falsos.

use std::cell::Cell;
use std::rc::Rc;

use eframe::egui::epaint::{ClippedShape, Shape, text::MissingGlyphPolicy};
use eframe::egui::{
    Context, Event, FullOutput, Key, Modifiers, MouseWheelSource, MouseWheelUnit, OutputCommand,
    PointerButton, Pos2, RawInput, Rect, Role, TouchPhase, Vec2, pos2, vec2,
};
use nucleo::modo::{
    Acao, Campo, Entrada, Erro, Modo, Passo, Resultado, Saida, Tecla, TipoCampo, modos,
};

use crate::Calculadora;
use crate::botao::{Grupo, Registro};
use crate::tema;
use comum::estado::{Aba, Comando, Estado};

/// Modo com um caso difícil por tecla.
#[derive(Default)]
struct Falso {
    contas: Rc<Cell<usize>>,
}

const fn tecla(id: &'static str, acao: Acao) -> Tecla {
    Tecla {
        id,
        rotulo: id,
        nome: id,
        acao,
    }
}

const NUMEROS: &str = "campos";
const TECLAS: [Tecla; 12] = [
    tecla(NUMEROS, Acao::Escolhe),
    tecla("texto", Acao::Escolhe),
    tecla("enorme", Acao::Escolhe),
    tecla("intervalo", Acao::Escolhe),
    tecla("matriz", Acao::Escolhe),
    tecla("erro", Acao::Escolhe),
    tecla("ans", Acao::Escolhe),
    tecla("sete", Acao::Escolhe),
    tecla("nᵏ A⁻¹ xₙ", Acao::Insere("^")),
    tecla("C", Acao::Insere("C(")),
    tecla("CR", Acao::Insere("CR(")),
    tecla("Ans", Acao::Insere("Ans")),
];

fn erro_comprido() -> String {
    "A probabilidade da interseção não pode ser maior que a de cada evento; confira. ".repeat(12)
}

fn exato_comprido() -> String {
    let digitos = "1234567890".repeat(32);
    nucleo::formato::milhar(&digitos)
}

impl Modo for Falso {
    fn id(&self) -> &'static str {
        "falso"
    }
    fn titulo(&self) -> &'static str {
        "Falso"
    }
    fn resumo(&self) -> &'static str {
        "Só para teste"
    }
    fn teclas(&self) -> &'static [Tecla] {
        &TECLAS
    }
    fn campos(&self, tecla: &str) -> Vec<Campo> {
        let (n, tipo) = match tecla {
            "texto" => (1, TipoCampo::Texto),
            "sete" => (7, TipoCampo::Numero),
            _ => (3, TipoCampo::Numero),
        };
        (0..n)
            .map(|i| Campo {
                id: format!("{tecla}{i}"),
                rotulo: format!("campo {i}"),
                padrao: "12".to_owned(),
                tipo,
            })
            .collect()
    }
    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        self.contas.set(self.contas.get() + 1);
        let ans = entrada.ans.unwrap_or(0.0);
        let numero = |texto: &str, valor| Resultado::Numero {
            texto: texto.to_owned(),
            valor,
        };
        let resultado = match entrada.tecla.as_str() {
            "erro" => return Err(Erro(erro_comprido())),
            "enorme" => numero("4,023873e2567", None),
            "intervalo" => Resultado::Intervalo {
                de: -123.456_789_12,
                ate: -0.000_123_456_789,
            },
            "matriz" => Resultado::Matriz(vec![vec![-1_234.567_89, -0.012_345, 1e-9, -7.5]; 4]),
            "ans" => numero(&format!("{}", ans + 1.0), Some(ans + 1.0)),
            _ => numero("7", Some(7.0)),
        };
        Ok(Saida {
            linha: format!("{}: {}", entrada.tecla, entrada.campos[0].1),
            resultado,
            passos: vec![Passo {
                titulo: "Título de passo comprido o bastante para quebrar em duas linhas".into(),
                conta: exato_comprido(),
            }],
            fatos: vec![
                ("Curto".into(), "0,5".into()),
                ("Valor exato".into(), exato_comprido()),
            ],
            grafico: None,
        })
    }
}

struct Bancada {
    ctx: Context,
    app: Calculadora,
    tamanho: Vec2,
}

impl Bancada {
    fn nova(modos: Vec<Box<dyn Modo>>) -> Self {
        let ctx = Context::default();
        ctx.enable_accesskit();
        // Quadradinho na tela derruba o teste.
        ctx.set_missing_glyph_policy(MissingGlyphPolicy::Panic);
        let app = Calculadora::nova(&ctx, Estado::novo(modos).unwrap());
        let mut b = Self {
            ctx,
            app,
            tamanho: vec2(800.0, 800.0),
        };
        b.assenta();
        b
    }

    fn falsa() -> Self {
        Self::nova(vec![Box::new(Falso::default())])
    }

    fn quadro(&mut self, events: Vec<Event>) -> FullOutput {
        let mut entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.tamanho)),
            events,
            ..Default::default()
        };
        self.app.separa_teclado(&mut entrada);
        let app = &mut self.app;
        self.ctx.run_ui(entrada, |ui| app.quadro(ui))
    }

    fn manda(&mut self, events: Vec<Event>) {
        self.quadro(events).drop_without_applying_deltas();
    }

    fn assenta(&mut self) {
        for _ in 0..3 {
            self.manda(vec![]);
        }
    }

    fn escreve(&mut self, texto: &str) {
        for c in texto.chars() {
            self.manda(vec![Event::Text(c.to_string())]);
        }
    }

    fn aperta_com(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.manda(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    fn aperta(&mut self, key: Key) {
        self.aperta_com(key, Modifiers::NONE);
    }

    fn botao(&self, nome: &str) -> Registro {
        self.app
            .botoes
            .iter()
            .find(|b| b.nome == nome)
            .unwrap_or_else(|| panic!("sem botão {nome}"))
            .clone()
    }

    fn clica(&mut self, nome: &str) {
        let pos = self.botao(nome).rect.center();
        self.manda(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.manda(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.assenta();
    }

    fn com_foco(&self) -> Registro {
        self.app.com_foco(&self.ctx).unwrap().clone()
    }

    /// Anda com Tab até o grupo e com as setas até o botão.
    fn vai_ate(&mut self, grupo: Grupo, nome: &str, seta: Key) {
        for _ in 0..20 {
            if self.com_foco().grupo == grupo {
                break;
            }
            self.aperta(Key::Tab);
        }
        for _ in 0..20 {
            if self.com_foco().nome == nome {
                return;
            }
            self.aperta(seta);
        }
        panic!("o teclado não chega em {nome}");
    }

    fn valor(&self) -> &str {
        self.app.estado.valor(self.app.estado.ativo())
    }

    fn visor(&self) -> String {
        match self.app.estado.resultado() {
            Ok(s) => comum::estado::em_texto(&s.resultado),
            Err(e) => e.0.clone(),
        }
    }
}

fn estado(tecla: &str) -> Estado {
    let mut e = Estado::novo(vec![Box::new(Falso::default())]).unwrap();
    let i = TECLAS.iter().position(|t| t.id == tecla).unwrap();
    e.executa(Comando::Funcao(i));
    e
}

fn digita(e: &mut Estado, texto: &str) {
    for c in texto.chars() {
        e.digita(c);
    }
}

fn funcao(e: &mut Estado, id: &str) {
    let i = TECLAS.iter().position(|t| t.id == id).unwrap();
    e.executa(Comando::Funcao(i));
}

// --- Estado puro ---

#[test]
fn numero_substitui_ao_entrar_e_edita_depois() {
    let mut e = estado(NUMEROS);
    digita(&mut e, "60");
    assert_eq!(e.valor(0), "60");
    e.executa(Comando::ProximoCampo);
    e.executa(Comando::Apaga);
    assert_eq!(e.valor(1), "1", "apagar edita o que estava lá");
    digita(&mut e, "5");
    assert_eq!(e.valor(1), "15");
    e.executa(Comando::ProximoCampo);
    e.executa(Comando::TrocaSinal);
    assert_eq!(e.valor(2), "−12");
    e.executa(Comando::TrocaSinal);
    assert_eq!(e.valor(2), "12");
    e.executa(Comando::ProximoCampo);
    assert_eq!(e.ativo(), 0, "a volta é circular");
    e.executa(Comando::CampoAnterior);
    assert_eq!(e.ativo(), 2);
}

#[test]
fn numero_aceita_so_o_que_e_numero() {
    for (digitado, fica) in [
        ("0", "0"),
        ("05", "5"),
        (".5", "0,5"),
        ("1,2.3", "1,23"),
        ("-,5", "−0,5"),
        ("-07", "−7"),
        ("5-3", "53"),
        ("x7(", "7"),
        ("1234567890123", "123456789012"),
    ] {
        let mut e = estado(NUMEROS);
        digita(&mut e, digitado);
        assert_eq!(e.valor(0), fica, "{digitado}");
    }
}

#[test]
fn texto_troca_operadores_e_respeita_o_limite() {
    let mut e = estado("texto");
    digita(&mut e, "C(5;2)*3/4-1.5^2! ");
    assert_eq!(e.valor(0), "C(5;2)×3÷4−1,5^2!");
    e.executa(Comando::Campo(0));
    digita(&mut e, "+");
    assert_eq!(e.valor(0), "C(5;2)×3÷4−1,5^2!+", "operador continua");
    e.executa(Comando::Campo(0));
    digita(&mut e, "9");
    assert_eq!(e.valor(0), "9", "o resto substitui");
    e.executa(Comando::Campo(0));
    e.executa(Comando::TrocaSinal);
    assert_eq!(e.valor(0), "9−");
    digita(&mut e, &"1".repeat(80));
    assert_eq!(e.valor(0).chars().count(), 60);
    funcao(&mut e, "CR");
    assert_eq!(e.valor(0).chars().count(), 60, "não entra pela metade");
}

#[test]
fn apagar_tira_o_texto_inserido_inteiro() {
    let mut e = estado("texto");
    for id in ["C", "CR", "Ans"] {
        funcao(&mut e, id);
    }
    assert_eq!(e.valor(0), "C(CR(Ans");
    for fica in ["C(CR(", "C(", "", ""] {
        e.executa(Comando::Apaga);
        assert_eq!(e.valor(0), fica);
    }
}

#[test]
fn inserir_so_vale_em_campo_de_texto() {
    let mut e = estado(NUMEROS);
    let i = TECLAS.iter().position(|t| t.id == "CR").unwrap();
    assert!(!e.disponivel(Comando::Funcao(i)));
    e.executa(Comando::Funcao(i));
    assert_eq!(e.valor(0), "12");
    funcao(&mut e, "texto");
    assert!(e.disponivel(Comando::Funcao(i)));
    assert!(!e.disponivel(Comando::ProximoCampo), "um campo só");
}

#[test]
fn memoria_e_ans_ignoram_resultado_sem_valor() {
    let mut e = estado(NUMEROS);
    assert!(!e.disponivel(Comando::UsaMemoria));
    e.executa(Comando::GuardaMemoria);
    assert_eq!(e.memoria(), Some(7.0));
    e.executa(Comando::Iguala);
    funcao(&mut e, "enorme");
    assert!(!e.disponivel(Comando::GuardaMemoria));
    e.executa(Comando::Iguala);
    funcao(&mut e, "ans");
    assert_eq!(
        comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado),
        "1",
        "Ans ficou vazio, e não com o 7 de antes"
    );
    e.executa(Comando::UsaMemoria);
    assert_eq!(e.valor(0), "7");
    digita(&mut e, "3");
    assert_eq!(e.valor(0), "3", "depois do MR o dígito substitui");
    funcao(&mut e, "texto");
    digita(&mut e, "2+");
    e.executa(Comando::UsaMemoria);
    assert_eq!(e.valor(0), "2+7");
}

#[test]
fn ans_so_anda_no_igual() {
    let texto = |e: &Estado| comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado);
    let mut e = estado("ans");
    assert_eq!(texto(&e), "1");
    e.executa(Comando::Iguala);
    assert_eq!(texto(&e), "1", "o visor não muda sozinho");
    e.executa(Comando::Iguala);
    assert_eq!(texto(&e), "2");
    assert_eq!(e.historico().len(), 2);
    assert_eq!(e.historico()[0].resultado, "2");
    e.executa(Comando::Restaura(1));
    assert_eq!(texto(&e), "1", "volta com o Ans daquela conta");
}

#[test]
fn historico_guarda_doze_sem_repetir_e_restaura() {
    let mut e = estado(NUMEROS);
    for n in 10..25 {
        e.executa(Comando::Campo(0));
        digita(&mut e, &n.to_string());
        e.executa(Comando::Iguala);
        e.executa(Comando::Iguala);
    }
    assert_eq!(e.historico().len(), 12);
    assert_eq!(e.historico()[0].linha, "campos: 24");
    assert_eq!(e.historico()[11].linha, "campos: 13");
    funcao(&mut e, "matriz");
    e.executa(Comando::Restaura(11));
    assert_eq!((e.valor(0), e.aba), ("13", Aba::Passos));
    assert!(e.acesa(&TECLAS[0]));
    assert!(e.disponivel(Comando::Iguala));
    funcao(&mut e, "erro");
    assert!(!e.disponivel(Comando::Iguala), "nada para guardar");
    e.executa(Comando::Iguala);
    assert_eq!(e.historico().len(), 12, "erro não vai para o histórico");
}

#[test]
fn so_recalcula_quando_a_entrada_muda() {
    let contas = Rc::new(Cell::new(0));
    let falso = Falso {
        contas: Rc::clone(&contas),
    };
    let mut b = Bancada::nova(vec![Box::new(falso)]);
    b.assenta();
    assert_eq!(contas.get(), 1);
    b.aperta(Key::Tab);
    b.escreve("12");
    assert_eq!(contas.get(), 3, "uma por dígito que mudou o valor");
    b.clica("Alternar tema claro e escuro");
    assert_eq!(contas.get(), 3);
}

// --- Interface ---

#[test]
fn mega_sena_pelo_teclado() {
    let mut b = Bancada::nova(modos());
    assert_eq!(b.app.estado.modo().titulo(), "Contagem");
    b.vai_ate(Grupo::Funcoes, "Combinação", Key::ArrowRight);
    b.aperta(Key::Enter);
    assert!(b.app.estado.historico().is_empty(), "Enter só escolheu");
    b.escreve("60");
    b.aperta(Key::Tab);
    b.escreve("6");
    assert_eq!(b.visor(), "50.063.860");
    b.aperta(Key::Enter);
    let h = &b.app.estado.historico()[0];
    assert_eq!(
        (h.linha.as_str(), h.resultado.as_str()),
        ("C(60; 6)", "50.063.860")
    );
}

#[test]
fn mega_sena_pelo_mouse() {
    let mut b = Bancada::nova(modos());
    for nome in [
        "Combinação",
        "6",
        "0",
        "Próximo campo",
        "6",
        "Guardar no histórico",
    ] {
        b.clica(nome);
    }
    assert_eq!(b.visor(), "50.063.860");
    assert_eq!(b.app.estado.historico()[0].resultado, "50.063.860");
    b.clica("Limpar histórico");
    assert!(b.app.estado.historico().is_empty());
}

#[test]
fn expressao_e_memoria_entre_modos() {
    let mut b = Bancada::nova(modos());
    b.clica("Guardar o resultado na memória");
    let guardado = b.app.estado.memoria().unwrap();
    b.clica("Trocar de modo");
    let expressao = modos()
        .iter()
        .position(|m| m.titulo() == "Expressão")
        .unwrap();
    let nome = format!(
        "{}. {}",
        modos()[expressao].titulo(),
        modos()[expressao].resumo()
    );
    b.clica(&nome);
    assert_eq!(b.app.estado.atual(), expressao);
    b.clica("Limpar o campo");
    b.clica("Usar o valor da memória");
    b.escreve("*2");
    assert_eq!(b.visor(), format!("{}", guardado * 2.0));
    b.aperta(Key::Enter);
    assert_eq!(b.app.estado.historico().len(), 1);
}

#[test]
fn mil_fatorial_nao_trava() {
    let mut b = Bancada::nova(modos());
    b.clica("Fatorial");
    let antes = std::time::Instant::now();
    b.escreve("1000");
    assert_eq!(b.visor(), "4,023873e2567");
    // Quatro contas e quatro quadros, sem otimização. A folga é para máquina
    // ocupada; o que se procura é travar, não medir.
    assert!(antes.elapsed().as_secs_f32() < 2.0);
    assert!(!b.app.estado.disponivel(Comando::GuardaMemoria));
}

#[test]
fn enter_e_espaco_nao_acionam_duas_vezes() {
    let mut b = Bancada::falsa();
    b.vai_ate(
        Grupo::Barra,
        "Alternar tema claro e escuro",
        Key::ArrowRight,
    );
    b.aperta(Key::Enter);
    assert_eq!(b.app.estado.escuro, Some(true), "uma troca só");
    assert!(b.app.estado.historico().is_empty(), "não valeu =");
    b.manda(vec![
        Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
        Event::Text(" ".into()),
    ]);
    assert_eq!(b.app.estado.escuro, Some(false));
    b.escreve("4");
    assert_eq!(b.valor(), "4");
    assert_eq!(b.com_foco().grupo, Grupo::Campos, "digitar volta ao campo");
    b.aperta(Key::Enter);
    assert_eq!(b.app.estado.historico().len(), 1);
}

#[test]
fn tab_passa_por_tudo_e_volta() {
    let mut b = Bancada::falsa();
    b.aperta(Key::Enter); // um item no histórico, para o painel ter botão
    let mut ida = vec![b.com_foco().comando];
    for _ in 0..7 {
        b.aperta(Key::Tab);
        ida.push(b.com_foco().comando);
    }
    assert_eq!(
        ida,
        [
            Comando::Campo(0),
            Comando::Campo(1),
            Comando::Campo(2),
            Comando::Funcao(0),
            Comando::Digita('7'),
            Comando::MostraAba(Aba::Historico),
            Comando::Restaura(0),
            Comando::AlternaMenu,
        ]
    );
    b.aperta(Key::Tab);
    assert_eq!(b.com_foco().comando, Comando::Campo(0));
    let mut volta = vec![];
    for _ in 0..8 {
        b.aperta_com(Key::Tab, Modifiers::SHIFT);
        volta.push(b.com_foco().comando);
    }
    ida.reverse();
    assert_eq!(volta, ida);
}

#[test]
fn setas_alcancam_todo_botao_do_grupo() {
    let mut b = Bancada::falsa();
    b.aperta(Key::Enter);
    let todos = b.app.botoes.clone();
    for grupo in [
        Grupo::Funcoes,
        Grupo::Teclado,
        Grupo::Abas,
        Grupo::Painel,
        Grupo::Barra,
    ] {
        let do_grupo: Vec<_> = todos.iter().filter(|x| x.grupo == grupo).collect();
        let mut vistos = vec![do_grupo[0].id];
        let mut i = 0;
        while i < vistos.len() {
            let de = todos.iter().find(|x| x.id == vistos[i]).unwrap();
            for d in [Vec2::LEFT, Vec2::RIGHT, Vec2::UP, Vec2::DOWN] {
                if let Some(id) = crate::vizinho(&todos, de, d)
                    && !vistos.contains(&id)
                {
                    vistos.push(id);
                }
            }
            i += 1;
        }
        assert_eq!(vistos.len(), do_grupo.len(), "{grupo:?}");
    }
}

#[test]
fn setas_e_apagar_no_campo() {
    let mut b = Bancada::falsa();
    b.aperta(Key::ArrowRight);
    b.aperta(Key::ArrowDown);
    assert_eq!(b.app.estado.ativo(), 2);
    b.aperta(Key::ArrowLeft);
    b.aperta(Key::Backspace);
    assert_eq!((b.app.estado.ativo(), b.valor()), (1, "1"));
    b.aperta(Key::Delete);
    assert_eq!(b.valor(), "");
    b.clica("campo 2: 12");
    assert_eq!(b.app.estado.ativo(), 2);
}

#[test]
fn f8_copia_e_avisa() {
    let mut b = Bancada::nova(nucleo::modo::modos());
    let copia = |b: &mut Bancada| {
        let saida = b.quadro(vec![Event::Key {
            key: Key::F8,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        let copiados = saida.platform_output.commands.iter();
        let texto = copiados.clone().find_map(|c| match c {
            OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        });
        let avisou = textos(&saida.shapes)
            .iter()
            .any(|(t, ..)| t.contains("copiado"));
        saida.drop_without_applying_deltas();
        (texto, avisou)
    };
    b.escreve("6");
    assert_eq!(copia(&mut b), (Some("720".to_owned()), true));
    assert_eq!(copia(&mut b), (Some("6! = 720".to_owned()), true));
    b.escreve("0");
    let (texto, _) = copia(&mut b);
    assert_eq!(texto, Some(b.visor()));
}

#[test]
fn menu_pelo_teclado() {
    let mut b = Bancada::nova(modos());
    b.vai_ate(Grupo::Barra, "Trocar de modo", Key::ArrowLeft);
    b.aperta(Key::Enter);
    b.assenta();
    assert!(b.app.estado.menu);
    assert_eq!(b.com_foco().comando, Comando::EscolheModo(0));
    b.escreve("9");
    b.aperta(Key::Escape);
    assert!(!b.app.estado.menu);
    b.assenta();
    assert_eq!(b.com_foco().comando, Comando::Campo(0));
    assert_ne!(b.valor(), "9", "com o menu aberto não se digita");
    b.clica("Trocar de modo");
    b.aperta(Key::ArrowDown);
    b.aperta(Key::Enter);
    b.assenta();
    assert_eq!((b.app.estado.atual(), b.app.estado.menu), (1, false));
    assert_eq!(b.com_foco().comando, Comando::Campo(0));
}

#[test]
fn painel_fecha_e_pede_a_janela_estreita() {
    use eframe::egui::{ViewportCommand, ViewportId};
    let mut b = Bancada::falsa();
    let pos = b.botao("Mostrar ou esconder o painel").rect.center();
    let clique = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    b.manda(vec![Event::PointerMoved(pos)]);
    b.manda(vec![clique(true)]);
    let saida = b.quadro(vec![clique(false)]);
    let pedidos = saida.viewport_output[&ViewportId::ROOT].commands.clone();
    saida.drop_without_applying_deltas();
    assert!(pedidos.contains(&ViewportCommand::InnerSize(vec2(400.0, 800.0))));
    b.tamanho.x = 400.0;
    b.assenta();
    assert!(b.app.botoes.iter().all(|x| x.grupo != Grupo::Abas));
    assert!(b.app.botoes.iter().all(|x| x.rect.right() <= 400.0));
}

#[test]
fn todo_botao_tem_nome_para_leitor_de_tela() {
    let mut b = Bancada::nova(modos());
    let saida = b.quadro(vec![]);
    let arvore = saida.platform_output.accesskit_update.clone().unwrap();
    saida.drop_without_applying_deltas();
    let botoes: Vec<_> = arvore
        .nodes
        .iter()
        .filter(|(_, no)| no.role() == Role::Button)
        .collect();
    assert!(botoes.len() >= b.app.botoes.len());
    for (_, no) in &botoes {
        assert!(no.label().is_some_and(|l| !l.is_empty()), "{no:?}");
    }
    for nome in [
        "Trocar de modo",
        "Alternar tema claro e escuro",
        "Mostrar ou esconder o painel",
        "Apagar",
        "Usar o valor da memória",
    ] {
        assert!(botoes.iter().any(|(_, no)| no.label() == Some(nome)));
    }
    let foco = b.com_foco().id.accesskit_id();
    assert_eq!(arvore.focus, foco, "o leitor sabe qual campo está ativo");
}

/// Junta os textos desenhados, com o retângulo e o recorte de cada um.
fn textos(formas: &[ClippedShape]) -> Vec<(String, Rect, Rect)> {
    fn junta(forma: &Shape, recorte: Rect, saida: &mut Vec<(String, Rect, Rect)>) {
        match forma {
            Shape::Text(t) => {
                saida.push((
                    t.galley.text().to_owned(),
                    t.visual_bounding_rect(),
                    recorte,
                ));
            }
            Shape::Vec(v) => v.iter().for_each(|f| junta(f, recorte, saida)),
            _ => {}
        }
    }
    let mut saida = vec![];
    for f in formas {
        junta(&f.shape, f.clip_rect, &mut saida);
    }
    saida
}

/// Nenhum texto passa da própria coluna, nem é cortado de lado.
fn confere_vazamento(b: &mut Bancada, caso: &str) {
    b.assenta();
    let saida = b.quadro(vec![]);
    let meio = if b.tamanho.x > 700.0 {
        400.0
    } else {
        b.tamanho.x
    };
    for (texto, r, recorte) in textos(&saida.shapes) {
        if !r.is_positive() {
            continue;
        }
        let (de, ate) = if r.center().x < meio {
            (0.0, meio)
        } else {
            (meio, b.tamanho.x)
        };
        let folga = 0.5;
        assert!(
            r.left() >= de - folga
                && r.right() <= ate + folga
                && r.left() >= recorte.left() - folga
                && r.right() <= recorte.right() + folga,
            "{caso}: {texto:?} vaza em {r:?}, recorte {recorte:?}"
        );
        // O painel rola; na coluna nada pode passar de cima ou de baixo.
        if r.center().x < meio {
            assert!(
                r.top() >= recorte.top() - folga && r.bottom() <= recorte.bottom() + folga,
                "{caso}: {texto:?} cortado em {r:?}, recorte {recorte:?}"
            );
        }
    }
    saida.drop_without_applying_deltas();
}

#[test]
fn resultados_longos_nao_vazam() {
    for tamanho in [vec2(800.0, 800.0), vec2(400.0, 800.0), vec2(340.0, 560.0)] {
        for t in TECLAS.iter().filter(|t| t.acao == Acao::Escolhe) {
            let mut b = Bancada::falsa();
            b.tamanho = tamanho;
            b.assenta();
            b.clica(t.nome);
            b.escreve("123456789012");
            confere_vazamento(&mut b, &format!("{} em {tamanho:?}", t.id));
            b.aperta(Key::Enter);
            confere_vazamento(&mut b, &format!("histórico de {} em {tamanho:?}", t.id));
        }
        let mut b = Bancada::falsa();
        b.tamanho = tamanho;
        b.assenta();
        b.clica("texto");
        b.escreve(&"C(60;6)+".repeat(8));
        confere_vazamento(&mut b, "conta de 60 letras");
        b.app.estado.menu = true;
        confere_vazamento(&mut b, "menu");
    }
}

#[test]
fn todas_as_teclas_reais_cabem() {
    for (m, modo) in modos().iter().enumerate() {
        for (i, t) in modo.teclas().iter().enumerate() {
            let mut b = Bancada::nova(modos());
            b.app.estado.executa(Comando::EscolheModo(m));
            b.app.estado.executa(Comando::Funcao(i));
            confere_vazamento(&mut b, t.id);
        }
    }
}

#[test]
fn painel_rola_pelo_teclado_e_pela_roda() {
    let onde = |b: &mut Bancada, procurado: &str| {
        for _ in 0..30 {
            b.manda(vec![]);
        }
        let saida = b.quadro(vec![]);
        // O último: o valor exato aparece no passo e no fato, nesta ordem.
        let achado = textos(&saida.shapes)
            .into_iter()
            .rfind(|(t, ..)| t == procurado)
            .map(|(_, r, _)| r);
        saida.drop_without_applying_deltas();
        achado
    };
    let mut b = Bancada::falsa();
    b.tamanho.y = 340.0;
    let topo = onde(&mut b, "1.").unwrap().top();
    assert!(
        onde(&mut b, "Curto").is_none_or(|r| r.top() > 340.0),
        "o conteúdo passa da janela"
    );
    for _ in 0..4 {
        b.aperta(Key::PageDown);
        onde(&mut b, "1.");
    }
    let fim = onde(&mut b, &exato_comprido()).unwrap();
    assert!(fim.bottom() <= 340.0, "os 320 dígitos aparecem até o fim");
    for _ in 0..4 {
        b.aperta(Key::PageUp);
        onde(&mut b, "1.");
    }
    assert_eq!(onde(&mut b, "1.").unwrap().top(), topo);
    b.manda(vec![Event::PointerMoved(pos2(600.0, 200.0))]);
    b.manda(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        source: MouseWheelSource::Unknown,
        delta: vec2(0.0, -100.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    }]);
    assert!(onde(&mut b, "1.").unwrap().top() < topo - 50.0, "a roda");
}

#[test]
fn sobrescrito_que_falta_vira_letra_menor() {
    let b = Bancada::falsa();
    let cor = tema::CLARO.texto;
    let monta = |t: &str| tema::trabalho(&b.ctx, t, 14.0, tema::Peso::Medio, cor);
    let job = monta("nᵏ");
    assert_eq!((job.text.as_str(), job.sections.len()), ("nk", 2));
    assert!(job.sections[1].format.font_id.size < job.sections[0].format.font_id.size);
    assert_eq!(monta("A⁻¹").text, "A−1", "o expoente muda inteiro");
    assert_eq!(monta("A⁻¹").sections.len(), 2);
    assert_eq!(monta("χ² ₁ ŷ ⌫ → Φ").sections.len(), 1, "a fonte tem");
    assert_eq!(monta("Aᵀ").text, "AT");
}

/// Resultado que não cabe em Ans não deixa o anterior no lugar.
#[test]
fn ans_nunca_e_de_uma_conta_antiga() {
    let mut e = Estado::novo(modos()).unwrap();
    let modo = |e: &mut Estado, id: &str| {
        let i = e.modos().iter().position(|m| m.id() == id).unwrap();
        e.executa(Comando::EscolheModo(i));
    };
    let calcula = |e: &mut Estado, texto: &str| {
        e.executa(Comando::Limpa);
        digita(e, texto);
        e.executa(Comando::Iguala);
    };
    modo(&mut e, "cont");
    calcula(&mut e, "5");
    calcula(&mut e, "1000");
    modo(&mut e, "expr");
    calcula(&mut e, "Ans÷2");
    let erro = e.resultado().as_ref().unwrap_err();
    assert!(erro.0.contains("Ans está vazio"), "{erro}");
    calcula(&mut e, "7");
    calcula(&mut e, "0,3^615");
    calcula(&mut e, "Ans×10^300");
    assert!(e.resultado().is_err());
    calcula(&mut e, "7");
    calcula(&mut e, "Ans+1");
    assert_eq!(
        comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado),
        "8"
    );
}

/// A conta restaurada leva o próprio Ans; a que não usa Ans deixa o atual.
#[test]
fn restaurar_devolve_o_ans_da_conta() {
    let mut e = Estado::novo(modos()).unwrap();
    let expr = e.modos().iter().position(|m| m.id() == "expr").unwrap();
    e.executa(Comando::EscolheModo(expr));
    let visor = |e: &Estado| comum::estado::em_texto(&e.resultado().as_ref().unwrap().resultado);
    for texto in ["5", "Ans×2", "100"] {
        e.executa(Comando::Limpa);
        digita(&mut e, texto);
        e.executa(Comando::Iguala);
    }
    e.executa(Comando::Restaura(1));
    assert_eq!(visor(&e), "10");
    digita(&mut e, "+1");
    assert_eq!(visor(&e), "11");
    e.executa(Comando::Restaura(0));
    assert_eq!(visor(&e), "100");
    e.executa(Comando::Limpa);
    digita(&mut e, "Ans");
    assert_eq!(visor(&e), "5");
}
