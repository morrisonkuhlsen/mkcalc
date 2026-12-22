//! Medidas, letra e as cores de `comum::paleta` no formato do egui.

use std::sync::Arc;

use comum::paleta::{self, Paleta};
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke,
    TextStyle, Theme, ThemePreference, Visuals,
};

pub struct Cores {
    pub fundo: Color32,
    pub fundo_teclado: Color32,
    pub tecla: Color32,
    pub linha: Color32,
    pub texto: Color32,
    pub secundario: Color32,
    pub destaque: Color32,
    pub sobre_destaque: Color32,
    pub erro: Color32,
}

/// Cor escrita como no DESIGN: `0xrrggbb`.
const fn hex(rgb: u32) -> Color32 {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

const fn de_paleta(p: &Paleta) -> Cores {
    Cores {
        fundo: hex(p.fundo),
        fundo_teclado: hex(p.fundo_teclado),
        tecla: hex(p.tecla),
        linha: hex(p.linha),
        texto: hex(p.texto),
        secundario: hex(p.secundario),
        destaque: hex(p.destaque),
        sobre_destaque: hex(p.sobre_destaque),
        erro: hex(p.erro),
    }
}

pub const CLARO: Cores = de_paleta(&paleta::CLARO);
pub const ESCURO: Cores = de_paleta(&paleta::ESCURO);

pub const fn cores(escuro: bool) -> &'static Cores {
    if escuro { &ESCURO } else { &CLARO }
}

/// Quanto a tecla se aproxima da cor do texto com o ponteiro em cima e apertada.
pub const REALCE_PONTEIRO: f32 = 0.06;
pub const REALCE_APERTADA: f32 = 0.14;
/// Quanto sobra de uma tecla desativada sobre o fundo.
pub const APAGADA: f32 = 0.4;

/// Segundos em que o visor confirma a cópia.
pub const AVISO: f64 = 2.5;

pub const COLUNA: f32 = 400.0;
pub const PAINEL: f32 = 400.0;
pub const ALTURA: f32 = 800.0;
/// Numa janela que o sistema não deixa crescer, o painel aparece a partir daqui.
pub const PAINEL_MINIMO: f32 = 240.0;
pub const JANELA_MINIMA: [f32; 2] = [340.0, 560.0];

pub const VAO: f32 = 4.0;
/// Teclas encostadas, sem divisória: escolha do Dante.
pub const VAO_TECLAS: f32 = 0.0;
pub const MARGEM: f32 = 8.0;
pub const MARGEM_TEXTO: f32 = 20.0;
pub const CANTO: u8 = 8;
pub const LINHA: f32 = 1.0;
pub const FOCO: f32 = 2.0;

pub const BARRA: f32 = 56.0;
pub const BOTAO_ICONE: f32 = 44.0;
pub const ICONE: f32 = 20.0;
pub const TRACO_ICONE: f32 = 1.5;

/// Largura da logo no visor.
pub const LOGO: f32 = 112.0;
pub const VISOR_MINIMO: f32 = 120.0;
pub const CAMPO: f32 = 56.0;
pub const BARRA_ATIVA: f32 = 2.0;
/// Traço curto sob a função escolhida.
pub const TRACO_FUNCAO: f32 = 16.0;
/// Espaço entre os campos, que só têm uma linha embaixo.
pub const VAO_CAMPOS: f32 = 16.0;
/// Respiro em volta do `=`, a única tecla cheia.
pub const FOLGA_IGUAL: f32 = 3.0;
pub const CAMPOS_POR_LINHA: usize = 5;
pub const FUNCAO: f32 = 44.0;
pub const TECLA: f32 = 56.0;
pub const COLUNAS: usize = 5;
pub const LINHAS_TECLADO: usize = 4;
/// Menor fração da altura das teclas quando a janela é baixa.
pub const ENCOLHE_ATE: f32 = 0.55;

pub const ITEM_MENU: f32 = 77.0;
pub const ITEM_MENU_MINIMO: f32 = 56.0;
pub const ITEM_HISTORICO: f32 = 68.0;
pub const VAO_ABAS: f32 = 20.0;
pub const VAO_PASSOS: f32 = 18.0;
pub const RECUO_PASSO: f32 = 26.0;
pub const VAO_FATOS: f32 = 12.0;
pub const BOTAO_LIMPAR: f32 = 160.0;
/// Passo de rolagem do painel com Page Up e Page Down.
pub const ROLAGEM: f32 = 300.0;

pub const T_RESULTADO: f32 = 48.0;
/// Abaixo deste tamanho o resultado quebra em linhas em vez de encolher mais.
pub const T_RESULTADO_MINIMO: f32 = 18.0;
pub const LINHAS_RESULTADO: usize = 4;
pub const APERTO_RESULTADO: f32 = -0.02;
pub const T_MATRIZ: f32 = 20.0;
pub const T_MATRIZ_GRANDE: f32 = 15.0;
pub const T_MATRIZ_MINIMO: f32 = 8.0;
pub const VAO_MATRIZ: f32 = 12.0;
pub const T_NUMERO: f32 = 22.0;
pub const T_EDICAO: f32 = 18.0;
pub const T_TITULO: f32 = 15.0;
pub const T_VALOR: f32 = 18.0;
pub const T_COMUM: f32 = 14.0;
pub const T_VALOR_MINIMO: f32 = 11.0;
/// Doze algarismos cabem assim num campo de cinco por linha.
pub const T_NUMERO_MINIMO: f32 = 8.0;
pub const T_PASSO: f32 = 15.0;
pub const T_FUNCAO: f32 = 14.0;
pub const T_FUNCAO_MINIMO: f32 = 9.0;
pub const T_APOIO: f32 = 13.0;
const ENTRELINHA: f32 = 1.5;
pub const T_ROTULO: f32 = 12.0;
pub const T_HISTORICO: f32 = 22.0;

/// Tamanho do sobrescrito improvisado, em fração da letra comum.
const ELEVADA: f32 = 0.68;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Peso {
    Normal,
    Medio,
    Forte,
}

impl Peso {
    fn familia(self) -> FontFamily {
        FontFamily::Name(
            match self {
                Self::Normal => "jetbrains-400",
                Self::Medio => "jetbrains-500",
                Self::Forte => "jetbrains-700",
            }
            .into(),
        )
    }

    pub fn fonte(self, tamanho: f32) -> FontId {
        FontId::new(tamanho, self.familia())
    }
}

/// Instala a letra e o estilo dos dois temas. Chame antes do primeiro quadro.
pub fn prepara(ctx: &egui::Context) {
    let mut fontes = FontDefinitions::default();
    let arquivos: [(Peso, &'static [u8]); 3] = [
        (
            Peso::Normal,
            include_bytes!("../fontes/JetBrainsMono-Regular.ttf"),
        ),
        (
            Peso::Medio,
            include_bytes!("../fontes/JetBrainsMono-Medium.ttf"),
        ),
        (
            Peso::Forte,
            include_bytes!("../fontes/JetBrainsMono-Bold.ttf"),
        ),
    ];
    for (peso, bytes) in arquivos {
        let familia = peso.familia();
        let nome = familia.to_string();
        fontes
            .font_data
            .insert(nome.clone(), Arc::new(FontData::from_static(bytes)));
        // As famílias com nome ficam só com a JetBrains Mono: assim `trabalho`
        // sabe quando a letra falta. As outras fontes são a reserva comum.
        fontes.families.insert(familia, vec![nome.clone()]);
        if peso == Peso::Normal {
            for reserva in [FontFamily::Proportional, FontFamily::Monospace] {
                fontes
                    .families
                    .entry(reserva)
                    .or_default()
                    .insert(0, nome.clone());
            }
        }
    }
    ctx.set_fonts(fontes);

    for (tema, escuro) in [(Theme::Light, false), (Theme::Dark, true)] {
        let c = cores(escuro);
        ctx.style_mut_of(tema, |estilo| {
            let mut v = if escuro {
                Visuals::dark()
            } else {
                Visuals::light()
            };
            v.override_text_color = Some(c.texto);
            v.panel_fill = c.fundo;
            v.window_fill = c.tecla;
            v.window_stroke = Stroke::new(LINHA, c.linha);
            v.extreme_bg_color = c.fundo_teclado;
            v.selection.bg_fill = mistura(c.fundo, c.destaque, 0.35);
            estilo.visuals = v;
            for (nome, fonte) in &mut estilo.text_styles {
                let tamanho = if *nome == TextStyle::Heading {
                    T_TITULO
                } else {
                    T_APOIO
                };
                *fonte = FontId::proportional(tamanho);
            }
        });
    }
}

pub fn aplica(ctx: &egui::Context, escuro: bool) {
    ctx.set_theme(if escuro {
        ThemePreference::Dark
    } else {
        ThemePreference::Light
    });
}

pub fn mistura(de: Color32, para: Color32, quanto: f32) -> Color32 {
    de.lerp_to_gamma(para, quanto)
}

pub fn canto() -> CornerRadius {
    CornerRadius::same(CANTO)
}

/// Como desenhar um caractere que a JetBrains Mono pode não ter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Modo {
    Comum,
    Reserva,
    Acima,
    Abaixo,
}

/// Letra comum e posição de um sobrescrito ou subscrito do Unicode.
fn desfaz(c: char) -> Option<(char, Modo)> {
    const ACIMA: (&str, &str) = (
        "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻᴬᴮᴰᴱᴳᴴᴵᴶᴷᴸᴹᴺᴼᴾᴿᵀᵁⱽᵂ",
        "0123456789+−=()abcdefghijklmnoprstuvwxyzABDEGHIJKLMNOPRTUVW",
    );
    const ABAIXO: (&str, &str) = (
        "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₕᵢⱼₖₗₘₙₒₚᵣₛₜᵤᵥₓ",
        "0123456789+−=()aehijklmnoprstuvx",
    );
    for ((origem, destino), modo) in [(ACIMA, Modo::Acima), (ABAIXO, Modo::Abaixo)] {
        if let Some(i) = origem.chars().position(|x| x == c) {
            return destino.chars().nth(i).map(|x| (x, modo));
        }
    }
    None
}

/// Texto pronto para o `egui`, sem quadradinho: sobrescrito que falta na fonte
/// vira a letra comum, menor e elevada.
pub fn trabalho(
    ctx: &egui::Context,
    texto: &str,
    tamanho: f32,
    peso: Peso,
    cor: Color32,
) -> LayoutJob {
    let fonte = peso.fonte(tamanho);
    let reserva = FontId::proportional(tamanho);
    let mut letras: Vec<(char, Modo)> = ctx.fonts_mut(|f| {
        texto
            .chars()
            .map(|c| {
                if c.is_control() || f.has_glyph(&fonte, c) {
                    (c, Modo::Comum)
                } else if let Some(par) = desfaz(c) {
                    par
                } else if f.has_glyph(&reserva, c) {
                    (c, Modo::Reserva)
                } else {
                    ('?', Modo::Comum)
                }
            })
            .collect()
    });
    // Em `⁻¹` só o sinal falta. O grupo inteiro muda junto, para não ficar com
    // duas alturas.
    let originais: Vec<char> = texto.chars().collect();
    for ordem in [false, true] {
        let mut anterior = Modo::Comum;
        for k in 0..letras.len() {
            let i = if ordem { letras.len() - 1 - k } else { k };
            if letras[i].1 == Modo::Comum
                && anterior != Modo::Comum
                && let Some(par) = desfaz(originais[i])
                && par.1 == anterior
            {
                letras[i] = par;
            }
            anterior = letras[i].1;
        }
    }

    let mut job = LayoutJob::default();
    let mut trecho = String::new();
    let mut i = 0;
    while i < letras.len() {
        let modo = letras[i].1;
        trecho.clear();
        while i < letras.len() && letras[i].1 == modo {
            trecho.push(letras[i].0);
            i += 1;
        }
        let (fonte, valign) = match modo {
            Modo::Comum => (fonte.clone(), Align::BOTTOM),
            Modo::Reserva => (reserva.clone(), Align::BOTTOM),
            Modo::Acima => (peso.fonte(tamanho * ELEVADA), Align::TOP),
            Modo::Abaixo => (peso.fonte(tamanho * ELEVADA), Align::BOTTOM),
        };
        let formato = TextFormat {
            font_id: fonte,
            color: cor,
            valign,
            ..Default::default()
        };
        job.append(&trecho, 0.0, formato);
    }
    if letras.is_empty() {
        job.append("", 0.0, TextFormat::simple(fonte, cor));
    }
    job
}

/// Entrelinha do texto corrido do painel.
pub fn espaca(mut job: LayoutJob) -> LayoutJob {
    let maior = job
        .sections
        .iter()
        .map(|s| s.format.font_id.size)
        .fold(0.0, f32::max);
    // Um sobrescrito com a mesma entrelinha do resto perderia a altura.
    for s in &mut job.sections {
        if s.format.font_id.size == maior {
            s.format.line_height = Some((maior * ENTRELINHA).round());
        }
    }
    job
}
