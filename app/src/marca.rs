//! Logo da MorrisonKühlsen, a mesma dos outros programas da casa.

use eframe::egui::{
    self, Color32, ColorImage, Context, Id, Rect, Role, Sense, TextureHandle, TextureOptions, Ui,
    WidgetInfo, pos2,
};

use crate::tema::{self, Cores};

/// Branca sobre transparente, para receber a cor do tema. Tem o dobro da
/// largura mostrada: reduzir mais que isso na tela serrilharia as letras.
const PNG: &[u8] = include_bytes!("../marca/morrison-kuhlsen.png");
const NOME: &str = "MorrisonKühlsen";

/// `None` só se o arquivo embutido não for um PNG; a calculadora segue sem ela.
fn textura(ctx: &Context) -> Option<TextureHandle> {
    let id = Id::unique("logo-morrison-kuhlsen");
    if let Some(pronta) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(pronta);
    }
    let lida = eframe::icon_data::from_png_bytes(PNG).ok()?;
    let lados = [lida.width as usize, lida.height as usize];
    let imagem = ColorImage::from_rgba_unmultiplied(lados, &lida.rgba);
    let nova = ctx.load_texture(NOME, imagem, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, nova.clone()));
    Some(nova)
}

/// Canto de cima do visor. Sai de cena quando a conta, que começa em `topo`,
/// precisa do espaço.
pub fn mostra(ui: &Ui, cores: &Cores, visor: Rect, topo: f32) {
    let Some(textura) = textura(ui.ctx()) else {
        return;
    };
    let lados = textura.resolution_vec2() * (tema::LOGO / textura.resolution_vec2().x);
    let onde = pos2(visor.left() + tema::MARGEM_TEXTO, visor.top() + tema::VAO);
    let rect = Rect::from_min_size(onde, lados);
    if rect.bottom() + tema::MARGEM > topo {
        return;
    }
    let inteira = Rect::from_min_max(egui::Pos2::ZERO, pos2(1.0, 1.0));
    let cor: Color32 = cores.secundario;
    ui.painter().image(textura.id(), rect, inteira, cor);
    ui.interact(rect, Id::unique("logo"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(Role::Image, true, NOME));
}

#[cfg(test)]
mod testes {
    #[test]
    fn logo_e_um_png_que_se_le() {
        let lida = eframe::icon_data::from_png_bytes(super::PNG).unwrap();
        assert_eq!(lida.width, 224);
        // Tem parte cheia e parte vazia: não virou um retângulo.
        let alfa = || lida.rgba.iter().skip(3).step_by(4);
        assert!(alfa().any(|a| *a == 0) && alfa().any(|a| *a == 255));
    }
}
