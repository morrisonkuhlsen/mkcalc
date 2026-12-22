//! Campos do modo, teclas de função e teclado numérico.

use eframe::egui::{Align2, Color32, Rect, Ui, Vec2, pos2, vec2};

use nucleo::modo::{Acao, TipoCampo};

use nucleo::idioma::{frase, marca_decimal};

use crate::botao::{Botao, Grupo, Letra, Quadro, escreve};
use crate::tema::{self, Peso};
use comum::estado::{Comando, Estado, LIMITE_NUMERO};

/// O `=` cheio termina na mesma margem do resultado e dos campos.
const MARGEM_TECLAS: Vec2 = vec2(tema::MARGEM_TEXTO - tema::FOLGA_IGUAL, tema::MARGEM);

/// Divide `rect` numa grade e devolve a célula, que pode ocupar mais colunas.
fn celula(rect: Rect, colunas: usize, altura: f32, vao: f32, i: usize, ocupa: usize) -> Rect {
    let largura = (rect.width() - (colunas as f32 - 1.0) * vao) / colunas as f32;
    let (l, c) = (i / colunas, i % colunas);
    let x = |coluna: usize| rect.left() + coluna as f32 * (largura + vao);
    let y = |linha: usize| rect.top() + linha as f32 * (altura + vao);
    // Bordas em ponto inteiro: teclas encostadas não deixam um fio entre elas.
    Rect::from_min_max(
        pos2(x(c).round(), y(l).round()),
        pos2((x(c + ocupa) - vao).round(), (y(l + 1) - vao).round()),
    )
}

/// Altura de `linhas` linhas de tecla, sem margem.
fn grade(linhas: usize, altura: f32, vao: f32) -> f32 {
    linhas as f32 * altura + linhas.saturating_sub(1) as f32 * vao
}

fn linhas_de_campos(n: usize) -> usize {
    match n {
        0 => 0,
        _ if n <= tema::CAMPOS_POR_LINHA => 1,
        _ => 2,
    }
}

/// Onde fica cada parte da coluna, de baixo para cima. O visor leva o resto.
pub struct Partes {
    pub visor: Rect,
    campos: Rect,
    funcoes: Rect,
    teclado: Rect,
    escala: f32,
}

pub fn divide(estado: &Estado, area: Rect) -> Partes {
    let campos = linhas_de_campos(estado.campos().len());
    let funcoes = estado.modo().teclas().len().div_ceil(tema::COLUNAS);
    let alturas = |escala: f32| {
        [
            grade(campos, tema::CAMPO, tema::VAO_CAMPOS) + tema::MARGEM,
            grade(funcoes, tema::FUNCAO * escala, tema::VAO_TECLAS) + 2.0 * tema::MARGEM,
            grade(tema::LINHAS_TECLADO, tema::TECLA * escala, tema::VAO_TECLAS)
                + 2.0 * tema::MARGEM,
        ]
    };
    // Janela baixa: encolhem as teclas, não o visor.
    let soma = |e: f32| alturas(e).iter().sum::<f32>();
    let (cheia, nada) = (soma(1.0), soma(0.0));
    let escala = ((area.height() - tema::VISOR_MINIMO - nada) / (cheia - nada))
        .clamp(tema::ENCOLHE_ATE, 1.0);
    let [h_campos, h_funcoes, h_teclado] = alturas(escala);

    let faixa = |baixo: f32, altura: f32| {
        Rect::from_min_max(pos2(area.left(), baixo - altura), pos2(area.right(), baixo))
    };
    let teclado = faixa(area.bottom(), h_teclado);
    let funcoes = faixa(teclado.top(), h_funcoes);
    let campos = faixa(funcoes.top(), h_campos);
    Partes {
        visor: Rect::from_min_max(area.min, pos2(area.right(), campos.top().max(area.top()))),
        campos,
        funcoes,
        teclado,
        escala,
    }
}

pub fn mostra(ui: &Ui, q: &mut Quadro, estado: &Estado, partes: &Partes) {
    campos(ui, q, estado, partes.campos);
    funcoes(ui, q, estado, partes.funcoes, partes.escala);
    teclado(ui, q, estado, partes.teclado, partes.escala);
}

fn campos(ui: &Ui, q: &mut Quadro, estado: &Estado, rect: Rect) {
    let c = q.cores;
    let n = estado.campos().len();
    if n == 0 {
        return;
    }
    let area = Rect::from_min_max(
        pos2(rect.left() + tema::MARGEM_TEXTO, rect.top()),
        pos2(
            rect.right() - tema::MARGEM_TEXTO,
            rect.bottom() - tema::MARGEM,
        ),
    );
    let colunas = n.div_ceil(linhas_de_campos(n));
    for (i, campo) in estado.campos().iter().enumerate() {
        let rect = celula(area, colunas, tema::CAMPO, tema::VAO_CAMPOS, i, 1);
        let valor = estado.valor(i);
        let ativo = i == estado.ativo();
        let dito = if valor.is_empty() {
            frase("vazio", "empty")
        } else {
            valor
        };
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Campos,
                indice: i,
                rect,
                nome: &format!("{}: {dito}", campo.rotulo),
                comando: Comando::Campo(i),
                fundo: c.fundo,
                ligado: true,
                marcado: Some(ativo),
                dica: valor.chars().count() > LIMITE_NUMERO,
            },
        );
        let texto = rect.shrink2(vec2(0.0, tema::MARGEM));
        escreve(
            ui,
            texto,
            Align2::LEFT_TOP,
            Letra {
                texto: &campo.rotulo,
                tamanho: tema::T_ROTULO,
                minimo: tema::T_FUNCAO_MINIMO,
                peso: Peso::Normal,
                cor: c.secundario,
            },
        );
        let mostrado = if valor.is_empty() { "–" } else { valor };
        // Conta se digita no fim, então o fim fica à vista. Número cortado no
        // começo parece outro número: ele encolhe e, em último caso, perde o fim.
        let (mostrado, minimo) = match campo.tipo {
            TipoCampo::Texto => (
                fim_que_cabe(ui, mostrado, texto.width()),
                tema::T_VALOR_MINIMO,
            ),
            TipoCampo::Numero => (mostrado.to_owned(), tema::T_NUMERO_MINIMO),
        };
        escreve(
            ui,
            texto,
            Align2::LEFT_BOTTOM,
            Letra {
                texto: &mostrado,
                tamanho: tema::T_VALOR,
                minimo,
                peso: Peso::Normal,
                cor: c.texto,
            },
        );
        let (grossura, cor) = if ativo {
            (tema::BARRA_ATIVA, c.destaque)
        } else {
            (tema::LINHA, c.linha)
        };
        let barra = rect.with_min_y(rect.bottom() - grossura);
        ui.painter().rect_filled(barra, 0.0, cor);
    }
}

fn fim_que_cabe(ui: &Ui, valor: &str, largura: f32) -> String {
    let fonte = Peso::Normal.fonte(tema::T_VALOR_MINIMO);
    let uma = ui.fonts_mut(|f| f.glyph_width(&fonte, '0')).max(1.0);
    let cabem = (largura / uma).floor() as usize;
    let n = valor.chars().count();
    if n <= cabem {
        return valor.to_owned();
    }
    let resto: String = valor.chars().skip(n + 1 - cabem.max(1)).collect();
    format!("…{resto}")
}

fn funcoes(ui: &Ui, q: &mut Quadro, estado: &Estado, rect: Rect, escala: f32) {
    let c = q.cores;
    let area = rect.shrink2(MARGEM_TECLAS);
    for (i, tecla) in estado.modo().teclas().iter().enumerate() {
        let comando = Comando::Funcao(i);
        let ligado = estado.disponivel(comando);
        let acesa = estado.acesa(tecla);
        let (cor, peso) = if acesa {
            (c.destaque, Peso::Forte)
        } else {
            (c.secundario, Peso::Normal)
        };
        let rect = celula(
            area,
            tema::COLUNAS,
            tema::FUNCAO * escala,
            tema::VAO_TECLAS,
            i,
            1,
        );
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Funcoes,
                indice: i,
                rect,
                nome: tecla.nome,
                comando,
                fundo: c.fundo,
                ligado,
                marcado: matches!(tecla.acao, Acao::Escolhe).then_some(acesa),
                dica: true,
            },
        );
        escreve(
            ui,
            rect.shrink2(vec2(tema::VAO, 0.0)),
            Align2::CENTER_CENTER,
            Letra {
                texto: tecla.rotulo,
                tamanho: tema::T_FUNCAO,
                minimo: tema::T_FUNCAO_MINIMO,
                peso,
                cor: q.cor(cor, ligado),
            },
        );
        if acesa {
            let traco = Rect::from_center_size(
                pos2(rect.center().x, rect.bottom() - tema::MARGEM),
                vec2(tema::TRACO_FUNCAO, tema::BARRA_ATIVA),
            );
            ui.painter().rect_filled(traco, 0.0, c.destaque);
        }
    }
}

#[derive(Clone, Copy)]
enum Cara {
    Numero,
    Edicao,
    Comum,
    Igual,
}

fn teclado(ui: &Ui, q: &mut Quadro, estado: &Estado, rect: Rect, escala: f32) {
    use Cara::{Comum, Edicao, Igual, Numero};
    use Comando::Digita;

    let c = q.cores;
    let area = rect.shrink2(MARGEM_TECLAS);
    let marca = marca_decimal().to_string();
    let teclas: [(&str, &str, Comando, Cara); 19] = [
        ("7", "7", Digita('7'), Numero),
        ("8", "8", Digita('8'), Numero),
        ("9", "9", Digita('9'), Numero),
        ("⌫", frase("Apagar", "Delete"), Comando::Apaga, Edicao),
        (
            "C",
            frase("Limpar o campo", "Clear the field"),
            Comando::Limpa,
            Comum,
        ),
        ("4", "4", Digita('4'), Numero),
        ("5", "5", Digita('5'), Numero),
        ("6", "6", Digita('6'), Numero),
        (
            "MS",
            frase(
                "Guardar o resultado na memória",
                "Store the result in memory",
            ),
            Comando::GuardaMemoria,
            Comum,
        ),
        (
            "MR",
            frase("Usar o valor da memória", "Use the value in memory"),
            Comando::UsaMemoria,
            Comum,
        ),
        ("1", "1", Digita('1'), Numero),
        ("2", "2", Digita('2'), Numero),
        ("3", "3", Digita('3'), Numero),
        (
            "←",
            frase("Campo anterior", "Previous field"),
            Comando::CampoAnterior,
            Edicao,
        ),
        (
            "→",
            frase("Próximo campo", "Next field"),
            Comando::ProximoCampo,
            Edicao,
        ),
        (
            "±",
            frase("Trocar sinal", "Change sign"),
            Comando::TrocaSinal,
            Numero,
        ),
        ("0", "0", Digita('0'), Numero),
        (
            &marca,
            frase("Vírgula", "Decimal point"),
            Digita(marca_decimal()),
            Numero,
        ),
        (
            "=",
            frase("Guardar no histórico", "Save to the history"),
            Comando::Iguala,
            Igual,
        ),
    ];
    for (i, (rotulo, nome, comando, cara)) in teclas.into_iter().enumerate() {
        let ligado = estado.disponivel(comando);
        let (fundo, cor, tamanho, peso, ocupa): (Color32, Color32, f32, Peso, usize) = match cara {
            Numero => (c.fundo, c.texto, tema::T_NUMERO, Peso::Normal, 1),
            Edicao => (c.fundo, c.secundario, tema::T_EDICAO, Peso::Normal, 1),
            Comum => (c.fundo, c.secundario, tema::T_COMUM, Peso::Normal, 1),
            Igual => (c.destaque, c.sobre_destaque, tema::T_NUMERO, Peso::Forte, 2),
        };
        let rect = celula(
            area,
            tema::COLUNAS,
            tema::TECLA * escala,
            tema::VAO_TECLAS,
            i,
            ocupa,
        );
        let rect = if matches!(cara, Igual) {
            rect.shrink(tema::FOLGA_IGUAL)
        } else {
            rect
        };
        q.botao(
            ui,
            &Botao {
                grupo: Grupo::Teclado,
                indice: i,
                rect,
                nome,
                comando,
                fundo,
                ligado,
                marcado: None,
                dica: false,
            },
        );
        escreve(
            ui,
            rect,
            Align2::CENTER_CENTER,
            Letra {
                texto: rotulo,
                tamanho,
                minimo: tema::T_FUNCAO_MINIMO,
                peso,
                cor: q.cor(cor, ligado),
            },
        );
    }
}
