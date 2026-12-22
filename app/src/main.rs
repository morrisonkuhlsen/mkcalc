#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod botao;
mod marca;
mod menu;
mod painel;
mod teclado;
mod tema;
#[cfg(test)]
mod testes;
mod visor;

use std::time::Duration;

use eframe::egui::{
    self, Color32, Context, Event, Key, Modifiers, RawInput, Rect, Theme, Ui, Vec2,
    ViewportCommand, pos2, vec2,
};

use botao::{Grupo, Quadro, Registro};
use comum::estado::{Comando, Estado};
use comum::idioma::{self, Idioma};

struct Calculadora {
    estado: Estado,
    /// Teclas apertadas desde o último quadro, tiradas da entrada do `egui`.
    fila: Vec<Event>,
    /// Botões do último quadro, por onde o teclado anda.
    botoes: Vec<Registro>,
    rolagem: f32,
    /// Até quando o visor confirma a cópia, no relógio do `egui`.
    aviso_ate: f64,
}

impl Calculadora {
    fn nova(ctx: &Context, estado: Estado) -> Self {
        tema::prepara(ctx);
        Self {
            estado,
            fila: Vec::new(),
            botoes: Vec::new(),
            rolagem: 0.0,
            aviso_ate: 0.0,
        }
    }

    /// Tira as teclas da calculadora antes que o `egui` as veja. Sem isso, Enter
    /// guardaria a conta e também apertaria o botão com foco, e o Tab andaria
    /// duas vezes. Atalhos com Ctrl, como copiar, passam.
    fn separa_teclado(&mut self, entrada: &mut RawInput) {
        entrada.events.retain(|e| {
            let nossa = match e {
                Event::Text(_) => true,
                Event::Key { key, .. } => matches!(
                    key,
                    Key::Tab
                        | Key::ArrowLeft
                        | Key::ArrowRight
                        | Key::ArrowUp
                        | Key::ArrowDown
                        | Key::Enter
                        | Key::Space
                        | Key::Escape
                        | Key::Backspace
                        | Key::Delete
                        | Key::PageUp
                        | Key::PageDown
                        | Key::F8
                ),
                _ => false,
            };
            if nossa {
                self.fila.push(e.clone());
            }
            !nossa
        });
    }

    fn escuro(&self, ctx: &Context) -> bool {
        self.estado
            .escuro
            .unwrap_or_else(|| ctx.system_theme() == Some(Theme::Dark))
    }

    fn quadro(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        // O leitor de tela pode ter posto o foco em outro campo.
        if let Some(Registro {
            grupo: Grupo::Campos,
            comando,
            ..
        }) = self.com_foco(&ctx).cloned()
            && comando != Comando::Campo(self.estado.ativo())
        {
            self.executa(&ctx, comando);
        }
        for evento in std::mem::take(&mut self.fila) {
            match evento {
                Event::Text(texto) => self.digita(&ctx, &texto),
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if !modifiers.ctrl && !modifiers.alt && !modifiers.command => {
                    self.tecla(&ctx, key, modifiers);
                }
                _ => {}
            }
        }

        let escuro = self.escuro(&ctx);
        tema::aplica(&ctx, escuro);
        let mut q = Quadro {
            cores: tema::cores(escuro),
            botoes: Vec::new(),
            pedidos: Vec::new(),
        };
        self.desenha(ui, &mut q);
        self.botoes = q.botoes;
        for comando in q.pedidos {
            self.executa(&ctx, comando);
            // O clique só muda a tela no quadro seguinte.
            ctx.request_repaint();
        }
        self.garante_foco(&ctx);
    }

    fn desenha(&mut self, ui: &mut Ui, q: &mut Quadro) {
        let tudo = ui.max_rect();
        ui.painter().rect_filled(tudo, 0.0, q.cores.fundo);
        let sobra = tudo.width() - tema::COLUNA;
        let com_painel = self.estado.painel && sobra >= tema::PAINEL_MINIMO;
        let largura = if com_painel {
            tema::COLUNA
        } else {
            tudo.width()
        };
        let coluna = Rect::from_min_size(tudo.min, vec2(largura, tudo.height()));
        let barra = coluna.with_max_y(coluna.top() + tema::BARRA);
        let corpo = coluna.with_min_y(barra.bottom());

        menu::barra(ui, q, &self.estado, barra);
        if self.estado.menu {
            menu::lista(ui, q, &self.estado, corpo);
        } else {
            let partes = teclado::divide(&self.estado, corpo);
            let falta = self.aviso_ate - ui.input(|i| i.time);
            let aviso = self.estado.aviso_de_copia().filter(|_| falta > 0.0);
            if aviso.is_some() {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f64(falta));
            }
            visor::mostra(ui, q, &self.estado, partes.visor, aviso);
            teclado::mostra(ui, q, &self.estado, &partes);
        }
        let rolagem = std::mem::take(&mut self.rolagem);
        if com_painel {
            let area = Rect::from_min_max(pos2(coluna.right(), tudo.top()), tudo.max);
            painel::mostra(ui, q, &self.estado, area, rolagem);
        }
    }

    fn com_foco(&self, ctx: &Context) -> Option<&Registro> {
        let id = ctx.memory(|m| m.focused())?;
        self.botoes.iter().find(|b| b.id == id)
    }

    /// Sem foco, quem recebe é o campo ativo ou, no menu, o modo atual.
    fn solta_foco(ctx: &Context) {
        if let Some(id) = ctx.memory(|m| m.focused()) {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
    }

    fn garante_foco(&self, ctx: &Context) {
        if self.com_foco(ctx).is_some() {
            return;
        }
        let grupo = if self.estado.menu {
            Grupo::Menu
        } else {
            Grupo::Campos
        };
        let destino = self
            .botoes
            .iter()
            .find(|b| b.grupo == grupo && b.comando == self.comando_natural());
        if let Some(b) = destino {
            ctx.memory_mut(|m| m.request_focus(b.id));
        }
    }

    fn comando_natural(&self) -> Comando {
        if self.estado.menu {
            Comando::EscolheModo(self.estado.atual())
        } else {
            Comando::Campo(self.estado.ativo())
        }
    }

    fn executa(&mut self, ctx: &Context, comando: Comando) {
        let antes = self.estado.ativo();
        match comando {
            // Partindo do tema do sistema, a troca tem de ser para o outro.
            Comando::AlternaTema => self.estado.escuro = Some(self.escuro(ctx)),
            Comando::AlternaPainel => {
                let largura = if self.estado.painel {
                    tema::COLUNA
                } else {
                    tema::COLUNA + tema::PAINEL
                };
                let altura = ctx.viewport_rect().height();
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(largura, altura)));
            }
            _ => {}
        }
        self.estado.executa(comando);
        let volta = matches!(
            comando,
            Comando::Campo(_)
                | Comando::Funcao(_)
                | Comando::EscolheModo(_)
                | Comando::Restaura(_)
                | Comando::LimpaHistorico
                | Comando::AlternaMenu
        );
        let no_campo = self.com_foco(ctx).is_none_or(|b| b.grupo == Grupo::Campos);
        if volta || (no_campo && antes != self.estado.ativo()) {
            Self::solta_foco(ctx);
        }
    }

    fn digita(&mut self, ctx: &Context, texto: &str) {
        if self.estado.menu {
            return;
        }
        for c in texto.chars() {
            if self.estado.digita(c) {
                Self::solta_foco(ctx);
            }
        }
    }

    fn tecla(&mut self, ctx: &Context, tecla: Key, modificadores: Modifiers) {
        let menu = self.estado.menu;
        let botao = self
            .com_foco(ctx)
            .filter(|b| b.grupo != Grupo::Campos)
            .cloned();
        match tecla {
            Key::Escape => {
                if menu {
                    self.estado.menu = false;
                }
                Self::solta_foco(ctx);
            }
            Key::Tab => self.anda_grupo(ctx, modificadores.shift),
            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown => {
                let direcao = match tecla {
                    Key::ArrowLeft => Vec2::LEFT,
                    Key::ArrowRight => Vec2::RIGHT,
                    Key::ArrowUp => Vec2::UP,
                    _ => Vec2::DOWN,
                };
                if let Some(b) = botao {
                    if let Some(id) = vizinho(&self.botoes, &b, direcao) {
                        ctx.memory_mut(|m| m.request_focus(id));
                    }
                } else if !menu {
                    let comando = if direcao.x + direcao.y < 0.0 {
                        Comando::CampoAnterior
                    } else {
                        Comando::ProximoCampo
                    };
                    self.executa(ctx, comando);
                }
            }
            Key::Enter | Key::Space => {
                if let Some(b) = botao {
                    self.executa(ctx, b.comando);
                } else if tecla == Key::Enter && !menu {
                    self.executa(ctx, Comando::Iguala);
                }
            }
            Key::Backspace | Key::Delete if !menu => {
                self.executa(
                    ctx,
                    if tecla == Key::Delete {
                        Comando::Limpa
                    } else {
                        Comando::Apaga
                    },
                );
                Self::solta_foco(ctx);
            }
            Key::F8 if !menu => {
                if let Some(texto) = self.estado.copia() {
                    ctx.copy_text(texto);
                    self.aviso_ate = ctx.input(|i| i.time) + tema::AVISO;
                }
            }
            Key::PageUp => self.rolagem -= tema::ROLAGEM,
            Key::PageDown => self.rolagem += tema::ROLAGEM,
            _ => {}
        }
    }

    /// Tab: cada campo é uma parada; as outras partes da tela, uma cada.
    fn anda_grupo(&mut self, ctx: &Context, para_tras: bool) {
        let aqui = self.com_foco(ctx).map_or(
            if self.estado.menu {
                Grupo::Menu
            } else {
                Grupo::Campos
            },
            |b| b.grupo,
        );
        let ativo = self.estado.ativo();
        let ultimo = self.estado.campos().len().saturating_sub(1);
        if aqui == Grupo::Campos && ativo != if para_tras { 0 } else { ultimo } {
            let i = if para_tras { ativo - 1 } else { ativo + 1 };
            return self.executa(ctx, Comando::Campo(i));
        }
        let mut grupos: Vec<Grupo> = self.botoes.iter().map(|b| b.grupo).collect();
        grupos.sort_unstable();
        grupos.dedup();
        let Some(i) = grupos.iter().position(|g| *g == aqui) else {
            return;
        };
        let passo = if para_tras { grupos.len() - 1 } else { 1 };
        let destino = grupos[(i + passo) % grupos.len()];
        if destino == Grupo::Campos {
            let i = if para_tras { ultimo } else { 0 };
            return self.executa(ctx, Comando::Campo(i));
        }
        let do_grupo = || self.botoes.iter().filter(|b| b.grupo == destino);
        // A barra não tem escolhido: os ligados dela são menu e painel abertos.
        let entrada = do_grupo()
            .find(|b| b.marcado && destino != Grupo::Barra)
            .or_else(|| do_grupo().next());
        if let Some(b) = entrada {
            ctx.memory_mut(|m| m.request_focus(b.id));
        }
    }
}

/// Botão mais perto na direção da seta, dentro do mesmo grupo.
fn vizinho(botoes: &[Registro], de: &Registro, direcao: Vec2) -> Option<egui::Id> {
    let lado = direcao.rot90();
    botoes
        .iter()
        .filter(|b| b.grupo == de.grupo && b.id != de.id)
        .filter_map(|b| {
            let d = b.rect.center() - de.rect.center();
            let frente = d.dot(direcao);
            let meia =
                (de.rect.size() * lado).length() / 2.0 + (b.rect.size() * lado).length() / 2.0;
            let desvio = d.dot(lado).abs();
            // Só vale quem está na mesma fileira ou coluna.
            (frente > 1.0 && desvio < meia).then_some((frente + desvio, b.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id)| id)
}

impl eframe::App for Calculadora {
    fn raw_input_hook(&mut self, _ctx: &Context, entrada: &mut RawInput) {
        self.separa_teclado(entrada);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.quadro(ui);
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        Color32::to_normalized_gamma_f32(visuals.panel_fill)
    }
}

fn main() -> eframe::Result {
    idioma::usar(idioma::do_sistema(Idioma::Portugues));
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([tema::COLUNA + tema::PAINEL, tema::ALTURA])
            .with_min_inner_size(tema::JANELA_MINIMA),
        // A letra vai no executável; assim a tela é igual em todo computador.
        system_font_fallback: false,
        ..Default::default()
    };
    eframe::run_native(
        "Termical",
        opcoes,
        Box::new(|cc| {
            let estado = Estado::novo(nucleo::modo::modos()).ok_or("nenhum modo para mostrar")?;
            Ok(Box::new(Calculadora::nova(&cc.egui_ctx, estado)))
        }),
    )
}
