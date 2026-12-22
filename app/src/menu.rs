//! Barra de cima e lista de modos.

use eframe::egui::{
    Align2, Pos2, Rect, ScrollArea, Shape, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2,
};
use nucleo::formato::numero;

use nucleo::idioma::frase;

use crate::botao::{Botao, Grupo, Letra, Quadro, escreve};
use crate::tema::{self, Peso};
use comum::estado::{Comando, Estado};

pub fn barra(ui: &Ui, q: &mut Quadro, estado: &Estado, rect: Rect) {
    let c = q.cores;
    let lado = tema::BOTAO_ICONE;
    let y = rect.top() + tema::MARGEM;
    let no = |x: f32| Rect::from_min_size(pos2(x, y), vec2(lado, lado));
    let menu = no(rect.left() + tema::MARGEM);
    let painel = no(rect.right() - tema::MARGEM - lado);
    let tema_ = no(painel.left() - tema::VAO - lado);
    let icones = [
        (
            menu,
            frase("Trocar de modo", "Switch mode"),
            Comando::AlternaMenu,
            Some(estado.menu),
        ),
        (
            tema_,
            frase(
                "Alternar tema claro e escuro",
                "Switch between light and dark",
            ),
            Comando::AlternaTema,
            None,
        ),
        (
            painel,
            frase("Mostrar ou esconder o painel", "Show or hide the panel"),
            Comando::AlternaPainel,
            Some(estado.painel),
        ),
    ];
    for (indice, (rect, nome, comando, marcado)) in icones.into_iter().enumerate() {
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Barra,
                indice,
                rect,
                nome,
                comando,
                fundo: c.fundo,
                ligado: true,
                marcado,
                dica: true,
            },
        );
    }
    let traco = Stroke::new(tema::TRACO_ICONE, c.texto);
    icone_menu(ui, menu.center(), traco);
    icone_tema(ui, tema_.center(), traco);
    icone_painel(ui, painel.center(), traco);

    let memoria = estado
        .memoria()
        .map(|v| format!("M {}", numero(v, 9)))
        .unwrap_or_default();
    let faixa = Rect::from_min_max(
        pos2(menu.right() + tema::VAO, y),
        pos2(tema_.left() - tema::VAO, y + lado),
    );
    let titulo = estado.modo().titulo();
    // O nome do modo manda; a memória fica com o resto da linha.
    let ocupa = ui
        .painter()
        .layout_job(tema::trabalho(
            ui.ctx(),
            titulo,
            tema::T_TITULO,
            Peso::Medio,
            c.texto,
        ))
        .size()
        .x
        .min(faixa.width());
    escreve(
        ui,
        faixa,
        Align2::LEFT_CENTER,
        Letra {
            texto: titulo,
            tamanho: tema::T_TITULO,
            minimo: tema::T_ROTULO,
            peso: Peso::Medio,
            cor: c.texto,
        },
    );
    let mut resto = faixa;
    resto.min.x += ocupa + tema::MARGEM;
    if resto.width() > 0.0 {
        escreve(
            ui,
            resto,
            Align2::RIGHT_CENTER,
            Letra {
                texto: &memoria,
                tamanho: tema::T_ROTULO,
                minimo: tema::T_FUNCAO_MINIMO,
                peso: Peso::Normal,
                cor: c.secundario,
            },
        );
    }
}

fn icone_menu(ui: &Ui, centro: Pos2, traco: Stroke) {
    for dy in [-5.0, 0.0, 5.0] {
        let y = centro.y + dy;
        let x = tema::ICONE * 0.4;
        ui.painter().hline(centro.x - x..=centro.x + x, y, traco);
    }
}

/// Círculo com a metade direita cheia.
fn icone_tema(ui: &Ui, centro: Pos2, traco: Stroke) {
    let raio = tema::ICONE * 0.36;
    ui.painter().circle_stroke(centro, raio, traco);
    let arco = (0..=24)
        .map(|i| {
            let a = std::f32::consts::PI * (i as f32 / 24.0 - 0.5);
            centro + vec2(a.cos(), a.sin()) * raio
        })
        .collect();
    ui.painter()
        .add(Shape::convex_polygon(arco, traco.color, Stroke::NONE));
}

fn icone_painel(ui: &Ui, centro: Pos2, traco: Stroke) {
    let quadro = Rect::from_center_size(centro, vec2(tema::ICONE * 0.8, tema::ICONE * 0.65));
    ui.painter()
        .rect_stroke(quadro, tema::TRACO_ICONE, traco, StrokeKind::Middle);
    ui.painter()
        .vline(centro.x + tema::ICONE * 0.1, quadro.y_range(), traco);
}

pub fn lista(ui: &mut Ui, q: &mut Quadro, estado: &Estado, rect: Rect) {
    let c = q.cores;
    ui.painter().rect_filled(rect, 0.0, c.fundo);
    let dentro = rect.shrink(tema::MARGEM);
    let n = estado.modos().len() as f32;
    let altura = ((dentro.height() - (n - 1.0) * tema::VAO) / n)
        .clamp(tema::ITEM_MENU_MINIMO, tema::ITEM_MENU);
    let mut filho = ui.new_child(UiBuilder::new().id_salt("menu").max_rect(dentro));
    filho.spacing_mut().item_spacing = vec2(0.0, tema::VAO);
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(&mut filho, |ui| {
            for (indice, modo) in estado.modos().iter().enumerate() {
                let (_, rect) = ui.allocate_space(vec2(ui.available_width(), altura));
                let marcado = indice == estado.atual();
                let titulo = if marcado { c.destaque } else { c.texto };
                q.botao(
                    ui,
                    &Botao {
                        grupo: Grupo::Menu,
                        indice,
                        rect,
                        nome: &format!("{}. {}", modo.titulo(), modo.resumo()),
                        comando: Comando::EscolheModo(indice),
                        fundo: c.fundo,
                        ligado: true,
                        marcado: Some(marcado),
                        dica: false,
                    },
                );
                let texto = rect.shrink2(vec2(tema::MARGEM_TEXTO - tema::MARGEM, 0.0));
                let meio = rect.center().y;
                for (rect, alinha, letra) in [
                    (
                        texto.with_max_y(meio + tema::LINHA),
                        Align2::LEFT_BOTTOM,
                        Letra {
                            texto: modo.titulo(),
                            tamanho: tema::T_TITULO,
                            minimo: tema::T_ROTULO,
                            peso: Peso::Medio,
                            cor: titulo,
                        },
                    ),
                    (
                        texto.with_min_y(meio + tema::LINHA),
                        Align2::LEFT_TOP,
                        Letra {
                            texto: modo.resumo(),
                            tamanho: tema::T_APOIO,
                            minimo: tema::T_VALOR_MINIMO,
                            peso: Peso::Normal,
                            cor: c.secundario,
                        },
                    ),
                ] {
                    escreve(ui, rect, alinha, letra);
                }
            }
        });
}
