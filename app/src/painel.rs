//! Passo a passo e histórico, ao lado da coluna.

use eframe::egui::{
    Align, Align2, Color32, Label, Layout, Rect, ScrollArea, Stroke, Ui, UiBuilder, pos2, vec2,
};
use nucleo::modo::Saida;

use nucleo::idioma::frase;

use crate::botao::{Botao, Grupo, Letra, Quadro, corta, escreve};
use crate::tema::{self, Peso};
use comum::estado::{Aba, Comando, Estado};

/// `rolagem` é quanto o Page Down pediu desde o último quadro.
pub fn mostra(ui: &mut Ui, q: &mut Quadro, estado: &Estado, rect: Rect, rolagem: f32) {
    let c = q.cores;
    ui.painter().vline(
        rect.left(),
        rect.y_range(),
        Stroke::new(tema::LINHA, c.linha),
    );
    // A aba Gráfico entra na fase 2, junto com quem desenha `Saida::grafico`.
    // Enquanto nenhum modo tem gráfico, ela não aparece.
    let abas = [
        (Aba::Passos, frase("Passo a passo", "Step by step")),
        (Aba::Historico, frase("Histórico", "History")),
    ];
    let mut x = rect.left() + tema::MARGEM_TEXTO;
    for (indice, (aba, nome)) in abas.into_iter().enumerate() {
        let acesa = estado.aba == aba;
        let cor = if acesa { c.texto } else { c.secundario };
        let largura = ui
            .painter()
            .layout_job(tema::trabalho(
                ui.ctx(),
                nome,
                tema::T_FUNCAO,
                Peso::Medio,
                cor,
            ))
            .size()
            .x;
        let area = Rect::from_min_size(
            pos2(x, rect.top() + tema::MARGEM),
            vec2(largura, tema::BOTAO_ICONE),
        );
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Abas,
                indice,
                rect: area,
                nome,
                comando: Comando::MostraAba(aba),
                fundo: c.fundo,
                ligado: true,
                marcado: Some(acesa),
                dica: false,
            },
        );
        escreve(
            ui,
            area,
            Align2::CENTER_CENTER,
            Letra {
                texto: nome,
                tamanho: tema::T_FUNCAO,
                minimo: tema::T_FUNCAO_MINIMO,
                peso: Peso::Medio,
                cor,
            },
        );
        if acesa {
            let barra = area.with_min_y(area.bottom() - tema::BARRA_ATIVA);
            ui.painter().rect_filled(barra, 0.0, c.destaque);
        }
        x += largura + tema::VAO_ABAS;
    }

    let dentro = Rect::from_min_max(
        pos2(
            rect.left() + tema::MARGEM_TEXTO,
            rect.top() + tema::MARGEM + tema::BOTAO_ICONE + tema::MARGEM_TEXTO,
        ),
        pos2(rect.right(), rect.bottom()),
    );
    // Cada aba guarda a própria posição de rolagem.
    let mut filho = ui.new_child(
        UiBuilder::new()
            .id_salt(("painel", estado.aba as u8))
            .max_rect(dentro),
    );
    ScrollArea::vertical()
        .auto_shrink(false)
        .show(&mut filho, |ui| {
            if rolagem != 0.0 {
                ui.scroll_with_delta(vec2(0.0, -rolagem));
            }
            ui.set_max_width(dentro.width() - tema::MARGEM_TEXTO);
            match estado.aba {
                Aba::Passos => match estado.resultado() {
                    Ok(saida) => passos(ui, q, saida),
                    Err(e) => {
                        texto(ui, &e.0, tema::T_FUNCAO, Peso::Normal, c.erro);
                    }
                },
                Aba::Historico => historico(ui, q, estado),
            }
            ui.add_space(tema::MARGEM_TEXTO);
        });
}

fn texto(ui: &mut Ui, texto: &str, tamanho: f32, peso: Peso, cor: Color32) {
    let job = tema::espaca(tema::trabalho(ui.ctx(), texto, tamanho, peso, cor));
    ui.add(Label::new(job).wrap());
}

fn passos(ui: &mut Ui, q: &Quadro, saida: &Saida) {
    let c = q.cores;
    ui.spacing_mut().item_spacing.y = 0.0;
    for (i, passo) in saida.passos.iter().enumerate() {
        let topo = ui.cursor().min;
        let numero = format!("{}.", i + 1);
        let numero = tema::trabalho(ui.ctx(), &numero, tema::T_PASSO, Peso::Normal, c.texto);
        let numero = ui.painter().layout_job(tema::espaca(numero));
        ui.painter().galley(topo, numero, c.texto);
        let largura = ui.available_width() - tema::RECUO_PASSO;
        let area = Rect::from_min_size(
            topo + vec2(tema::RECUO_PASSO, 0.0),
            vec2(largura, ui.available_height()),
        );
        ui.scope_builder(
            UiBuilder::new().id_salt(("passo", i)).max_rect(area),
            |ui| {
                texto(ui, &passo.titulo, tema::T_PASSO, Peso::Normal, c.secundario);
                texto(ui, &passo.conta, tema::T_PASSO, Peso::Medio, c.texto);
            },
        );
        ui.add_space(tema::VAO_PASSOS);
    }
    if !saida.passos.is_empty() && !saida.fatos.is_empty() {
        ui.add_space(tema::VAO_FATOS);
    }
    for (nome, valor) in &saida.fatos {
        fato(ui, q, nome, valor);
        ui.add_space(tema::VAO_FATOS);
    }
}

/// Nome à esquerda e valor à direita; valor comprido desce para a linha de baixo.
fn fato(ui: &mut Ui, q: &Quadro, nome: &str, valor: &str) {
    let c = q.cores;
    let largura = ui.available_width();
    let monta = |t, peso, cor| tema::espaca(tema::trabalho(ui.ctx(), t, tema::T_FUNCAO, peso, cor));
    let job_nome = monta(nome, Peso::Normal, c.secundario);
    let job_valor = monta(valor, Peso::Medio, c.texto);
    let mede = |job: &eframe::egui::text::LayoutJob| ui.painter().layout_job(job.clone()).size().x;
    if mede(&job_nome) + 2.0 * tema::MARGEM + mede(&job_valor) <= largura {
        ui.horizontal(|ui| {
            ui.add(Label::new(job_nome).extend());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Label::new(job_valor).extend());
            });
        });
    } else {
        ui.add(Label::new(job_nome).wrap());
        ui.add(Label::new(job_valor).wrap());
    }
}

fn historico(ui: &mut Ui, q: &mut Quadro, estado: &Estado) {
    let c = q.cores;
    ui.spacing_mut().item_spacing.y = tema::VAO;
    if estado.historico().is_empty() {
        let aviso = frase(
            "Aperte = para guardar um cálculo aqui.",
            "Press = to save a calculation here.",
        );
        return texto(ui, aviso, tema::T_FUNCAO, Peso::Normal, c.secundario);
    }
    for (indice, h) in estado.historico().iter().enumerate() {
        let (_, rect) = ui.allocate_space(vec2(ui.available_width(), tema::ITEM_HISTORICO));
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Painel,
                indice,
                rect,
                nome: &format!(
                    "{} {} {}",
                    frase("Voltar a", "Back to"),
                    h.linha,
                    h.resultado
                ),
                comando: Comando::Restaura(indice),
                fundo: c.fundo,
                ligado: true,
                marcado: None,
                dica: false,
            },
        );
        let area = rect.shrink2(vec2(tema::VAO, tema::MARGEM));
        let linha = tema::trabalho(
            ui.ctx(),
            &h.linha,
            tema::T_APOIO,
            Peso::Normal,
            c.secundario,
        );
        let linha = ui.painter().layout_job(corta(linha, area.width(), 1));
        let onde = pos2(area.right() - linha.size().x, area.top());
        ui.painter().galley(onde, linha, c.secundario);
        escreve(
            ui,
            area,
            Align2::RIGHT_BOTTOM,
            Letra {
                texto: &h.resultado,
                tamanho: tema::T_HISTORICO,
                minimo: tema::T_APOIO,
                peso: Peso::Normal,
                cor: c.texto,
            },
        );
    }
    let (_, faixa) = ui.allocate_space(vec2(ui.available_width(), tema::BOTAO_ICONE));
    let rect = faixa.with_min_x(faixa.right() - tema::BOTAO_LIMPAR);
    let nome = frase("Limpar histórico", "Clear history");
    q.botao(
        ui,
        &Botao {
            grupo: Grupo::Painel,
            indice: estado.historico().len(),
            rect,
            nome,
            comando: Comando::LimpaHistorico,
            fundo: c.fundo,
            ligado: true,
            marcado: None,
            dica: false,
        },
    );
    escreve(
        ui,
        rect,
        Align2::CENTER_CENTER,
        Letra {
            texto: nome,
            tamanho: tema::T_FUNCAO,
            minimo: tema::T_FUNCAO_MINIMO,
            peso: Peso::Normal,
            cor: c.secundario,
        },
    );
}
