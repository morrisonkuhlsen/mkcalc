//! Linha da conta e resultado.

use std::sync::Arc;

use eframe::egui::{
    self, Align, Galley, Id, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2,
};
use nucleo::formato::numero;
use nucleo::modo::Resultado;

use crate::botao::{Quadro, corta};
use crate::marca;
use crate::tema::{self, Peso};
use comum::estado::{ALGARISMOS_MATRIZ, Estado, em_texto};

enum Miolo {
    Texto(Arc<Galley>),
    /// Células por linha, e a largura e a altura de cada célula.
    Matriz(Vec<Vec<Arc<Galley>>>, egui::Vec2),
}

/// `aviso` toma o lugar da linha da conta por um instante.
pub fn mostra(ui: &Ui, q: &Quadro, estado: &Estado, rect: Rect, aviso: Option<&str>) {
    let c = q.cores;
    let area = rect.shrink2(vec2(tema::MARGEM_TEXTO, 0.0));
    let (linha, cor_linha, dito) = match estado.resultado() {
        Ok(s) => (s.linha.as_str(), c.secundario, em_texto(&s.resultado)),
        Err(e) => (e.0.as_str(), c.erro, String::new()),
    };
    let (linha, cor_linha) = aviso.map_or((linha, cor_linha), |a| (a, c.destaque));
    let miolo = match estado.resultado() {
        Ok(saida) => match &saida.resultado {
            Resultado::Matriz(linhas) => matriz(ui, q, linhas, area.width()),
            outro => Miolo::Texto(grande(ui, q, &em_texto(outro), area.width())),
        },
        Err(_) => Miolo::Texto(grande(ui, q, "—", area.width())),
    };
    let altura_miolo = match &miolo {
        Miolo::Texto(g) => g.size().y,
        Miolo::Matriz(l, celula) => l.len() as f32 * celula.y,
    };

    // A linha pequena usa o que o resultado deixar livre.
    let job = tema::trabalho(ui.ctx(), linha, tema::T_APOIO, Peso::Normal, cor_linha);
    let uma = ui.fonts_mut(|f| f.row_height(&Peso::Normal.fonte(tema::T_APOIO)));
    let livres = ((area.height() - altura_miolo - 2.0 * tema::VAO) / uma).floor();
    let mut job = corta(job, area.width(), (livres.max(1.0)) as usize);
    job.halign = Align::RIGHT;
    let pequena = ui.painter().layout_job(job);
    let cortada = pequena.elided;

    let total = pequena.size().y + tema::VAO + altura_miolo;
    let topo = area.center().y - total / 2.0;
    marca::mostra(ui, c, rect, topo);
    let pinta = ui.painter_at(rect);
    let base = topo + pequena.size().y + tema::VAO;
    pinta.galley(pos2(area.right(), topo), pequena, cor_linha);
    match miolo {
        Miolo::Texto(g) => {
            pinta.galley(pos2(area.right(), base), g, c.texto);
        }
        Miolo::Matriz(linhas, celula) => {
            let colunas = linhas.first().map_or(0, Vec::len) as f32;
            let folga = tema::VAO_MATRIZ;
            let direita = area.right() - folga;
            let esquerda = direita - colunas * celula.x - (colunas - 1.0).max(0.0) * folga;
            let faixa = base..=base + altura_miolo;
            for x in [esquerda - folga, area.right()] {
                pinta.vline(x, faixa.clone(), Stroke::new(tema::LINHA, c.secundario));
            }
            for (i, l) in linhas.into_iter().enumerate() {
                for (j, g) in l.into_iter().enumerate() {
                    let fim = esquerda + (j as f32 + 1.0) * celula.x + j as f32 * folga;
                    let onde = pos2(fim - g.size().x, base + i as f32 * celula.y);
                    pinta.galley(onde, g, c.texto);
                }
            }
        }
    }

    let id = Id::unique("visor");
    let resposta = ui.interact(rect, id, Sense::hover());
    let dito = format!("{linha} {dito}");
    resposta.widget_info(|| WidgetInfo::labeled(Role::Label, true, dito.trim()));
    // O leitor de tela lê o resultado novo sem a pessoa sair do campo.
    ui.ctx().accesskit_node_builder(id, |no| {
        no.set_live(egui::accesskit::Live::Polite);
    });
    if cortada {
        resposta.on_hover_text(tema::trabalho(
            ui.ctx(),
            linha,
            tema::T_APOIO,
            Peso::Normal,
            cor_linha,
        ));
    }
}

fn grande(ui: &Ui, q: &Quadro, texto: &str, largura: f32) -> Arc<Galley> {
    let monta = |tamanho: f32| {
        let mut job = tema::trabalho(ui.ctx(), texto, tamanho, Peso::Normal, q.cores.texto);
        for s in &mut job.sections {
            s.format.extra_letter_spacing = tamanho * tema::APERTO_RESULTADO;
        }
        job.halign = Align::RIGHT;
        job
    };
    let inteira = ui.painter().layout_job(monta(tema::T_RESULTADO));
    if inteira.size().x <= largura {
        return inteira;
    }
    // Um pouco menos que o exato: o arredondamento do glifo ao pixel engorda a linha.
    let cabe = (tema::T_RESULTADO * largura / inteira.size().x * 0.99).floor();
    let job = if cabe >= tema::T_RESULTADO_MINIMO {
        monta(cabe)
    } else {
        corta(
            monta(tema::T_RESULTADO_MINIMO),
            largura,
            tema::LINHAS_RESULTADO,
        )
    };
    ui.painter().layout_job(job)
}

fn matriz(ui: &Ui, q: &Quadro, linhas: &[Vec<f64>], largura: f32) -> Miolo {
    let colunas = linhas.first().map_or(0, Vec::len);
    let textos: Vec<Vec<String>> = linhas
        .iter()
        .map(|l| l.iter().map(|v| numero(*v, ALGARISMOS_MATRIZ)).collect())
        .collect();
    let monta = |tamanho: f32| -> (Vec<Vec<Arc<Galley>>>, egui::Vec2) {
        let galeras: Vec<Vec<Arc<Galley>>> = textos
            .iter()
            .map(|l| {
                l.iter()
                    .map(|t| {
                        let job = tema::trabalho(ui.ctx(), t, tamanho, Peso::Normal, q.cores.texto);
                        ui.painter().layout_job(job)
                    })
                    .collect()
            })
            .collect();
        let maior = galeras
            .iter()
            .flatten()
            .fold(egui::Vec2::ZERO, |m, g| m.max(g.size()));
        (galeras, maior)
    };
    let tamanho = if linhas.len() > 3 || colunas > 3 {
        tema::T_MATRIZ_GRANDE
    } else {
        tema::T_MATRIZ
    };
    let (galeras, celula) = monta(tamanho);
    let vaos = (colunas as f32 + 1.0) * tema::VAO_MATRIZ;
    let ocupa = colunas as f32 * celula.x;
    if ocupa + vaos <= largura {
        return Miolo::Matriz(galeras, celula);
    }
    let cabe = (tamanho * (largura - vaos) / ocupa * 0.99).max(tema::T_MATRIZ_MINIMO);
    let (galeras, celula) = monta(cabe);
    Miolo::Matriz(galeras, celula)
}
