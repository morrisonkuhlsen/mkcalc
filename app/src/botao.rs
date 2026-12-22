//! O botão de todas as partes da tela: clique, nome para leitor de tela e
//! registro para o teclado chegar nele.

use eframe::egui::text::LayoutJob;
use eframe::egui::{
    self, Align2, Color32, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
};

use crate::tema::{self, Cores};
use comum::estado::Comando;

/// Parte da tela que o Tab visita de uma vez; dentro dela andam as setas.
/// A ordem é a do Tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Grupo {
    Campos,
    Menu,
    Funcoes,
    Teclado,
    Abas,
    Painel,
    Barra,
}

/// Botão ligado que está na tela, para o teclado encontrar.
#[derive(Debug, Clone)]
pub struct Registro {
    pub id: Id,
    pub grupo: Grupo,
    pub rect: Rect,
    pub comando: Comando,
    pub marcado: bool,
    #[cfg(test)]
    pub nome: String,
}

/// O que as partes da tela precisam para desenhar um quadro.
pub struct Quadro {
    pub cores: &'static Cores,
    pub botoes: Vec<Registro>,
    pub pedidos: Vec<Comando>,
}

pub struct Botao<'a> {
    pub grupo: Grupo,
    pub indice: usize,
    pub rect: Rect,
    pub nome: &'a str,
    pub comando: Comando,
    pub fundo: Color32,
    pub ligado: bool,
    /// `None` quando o botão não tem estado de escolhido.
    pub marcado: Option<bool>,
    pub dica: bool,
}

impl Quadro {
    /// Pinta o fundo e trata o clique. O conteúdo é de quem chama.
    pub fn botao(&mut self, ui: &Ui, b: &Botao<'_>) -> Response {
        let id = Id::unique(("botao", b.grupo, b.indice));
        let sentido = if b.ligado {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resposta = ui.interact(b.rect, id, sentido);
        resposta.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::Button, b.ligado, b.nome);
            info.selected = b.marcado;
            info
        });
        if b.ligado {
            self.botoes.push(Registro {
                id,
                grupo: b.grupo,
                rect: b.rect,
                comando: b.comando,
                marcado: b.marcado == Some(true),
                #[cfg(test)]
                nome: b.nome.to_owned(),
            });
            if resposta.clicked() {
                self.pedidos.push(b.comando);
            }
        }

        let realce = if !b.ligado {
            0.0
        } else if resposta.is_pointer_button_down_on() {
            tema::REALCE_APERTADA
        } else if resposta.hovered() {
            tema::REALCE_PONTEIRO
        } else {
            0.0
        };
        let fundo = if b.ligado {
            tema::mistura(b.fundo, self.cores.texto, realce)
        } else {
            b.fundo.gamma_multiply(tema::APAGADA)
        };
        ui.painter().rect_filled(b.rect, tema::canto(), fundo);
        // O campo ativo já tem a barra e o menu ganha um traço ao lado; o anel
        // mostra o foco no resto.
        if resposta.has_focus() && b.grupo == Grupo::Menu {
            let traco = b.rect.shrink2(egui::vec2(0.0, tema::MARGEM));
            let traco = traco.with_max_x(traco.left() + tema::BARRA_ATIVA);
            ui.painter().rect_filled(traco, 0.0, self.cores.destaque);
        } else if resposta.has_focus() && b.grupo != Grupo::Campos {
            ui.painter().rect_stroke(
                b.rect,
                tema::canto(),
                Stroke::new(tema::FOCO, self.cores.texto),
                StrokeKind::Inside,
            );
        }
        if resposta.gained_focus() {
            resposta.scroll_to_me(None);
        }
        if b.dica && resposta.hovered() {
            let dica = tema::trabalho(
                ui.ctx(),
                b.nome,
                tema::T_APOIO,
                tema::Peso::Normal,
                self.cores.texto,
            );
            return resposta.on_hover_text(dica);
        }
        resposta
    }

    pub fn cor(&self, cor: Color32, ligado: bool) -> Color32 {
        if ligado {
            cor
        } else {
            cor.gamma_multiply(tema::APAGADA)
        }
    }
}

/// Um texto e o jeito de desenhá-lo.
#[derive(Clone, Copy)]
pub struct Letra<'a> {
    pub texto: &'a str,
    pub tamanho: f32,
    pub minimo: f32,
    pub peso: tema::Peso,
    pub cor: Color32,
}

/// Escreve numa linha, encolhendo até `minimo` e cortando o que ainda sobrar.
pub fn escreve(ui: &Ui, rect: Rect, alinha: Align2, letra: Letra<'_>) {
    let monta = |tamanho| tema::trabalho(ui.ctx(), letra.texto, tamanho, letra.peso, letra.cor);
    let mut galera = ui.painter().layout_job(monta(letra.tamanho));
    if galera.size().x > rect.width() {
        let cabe = letra.tamanho * rect.width() / galera.size().x;
        let job = corta(monta(cabe.max(letra.minimo)), rect.width(), 1);
        galera = ui.painter().layout_job(job);
    }
    let onde = alinha.align_size_within_rect(galera.size(), rect);
    ui.painter().galley(onde.min, galera, letra.cor);
}

/// Limita a largura e o número de linhas, com reticências no fim.
pub fn corta(mut job: LayoutJob, largura: f32, linhas: usize) -> LayoutJob {
    job.wrap = egui::text::TextWrapping {
        max_width: largura,
        max_rows: linhas,
        break_anywhere: linhas == 1,
        ..Default::default()
    };
    job
}
