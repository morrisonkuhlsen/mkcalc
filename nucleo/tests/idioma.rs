//! A versão em inglês: nada em português escapa, e os números são os mesmos.

use nucleo::expressao::resolver;
use nucleo::formato::{ler_numero, numero, para_campo};
use nucleo::idioma::{Idioma, usar};
use nucleo::modo::{Entrada, Resultado, TipoCampo, modos};

/// Palavras e letras que só aparecem em português.
fn em_portugues(texto: &str) -> bool {
    let baixo = texto.to_lowercase();
    baixo.chars().any(|c| "ãõçáéíóúâêô".contains(c))
        || baixo.split(|c: char| !c.is_alphabetic()).any(|p| {
            matches!(
                p,
                "de" | "que"
                    | "um"
                    | "uma"
                    | "os"
                    | "com"
                    | "sem"
                    | "para"
                    | "conta"
                    | "campo"
                    | "por"
                    | "valor"
                    | "some"
                    | "divida"
                    | "multiplique"
                    | "calcule"
                    | "resultado"
                    | "pede"
                    | "falta"
                    | "entre"
                    | "repete"
                    | "exato"
                    | "fatorial"
                    | "mais"
            )
        })
}

fn textos(texto_dos_campos: &[&str]) -> Vec<String> {
    let mut saida = Vec::new();
    for modo in modos() {
        saida.extend([modo.titulo().to_owned(), modo.resumo().to_owned()]);
        for tecla in modo.teclas() {
            saida.extend([tecla.nome.to_owned(), tecla.rotulo.to_owned()]);
            let campos = modo.campos(tecla.id);
            saida.extend(campos.iter().map(|c| c.rotulo.clone()));
            let padroes: Vec<String> = campos.iter().map(|c| c.padrao.clone()).collect();
            let dados = std::iter::once(padroes).chain(
                texto_dos_campos
                    .iter()
                    .map(|t| vec![(*t).to_owned(); campos.len()]),
            );
            for valores in dados {
                let entrada = Entrada {
                    tecla: tecla.id.to_owned(),
                    campos: campos.iter().map(|c| c.id.clone()).zip(valores).collect(),
                    ..Entrada::default()
                };
                match modo.calcular(&entrada) {
                    Err(e) => saida.push(e.0),
                    Ok(s) => {
                        saida.push(s.linha);
                        if let Resultado::Numero { texto, .. } = s.resultado {
                            saida.push(texto);
                        }
                        saida.extend(s.passos.into_iter().flat_map(|p| [p.titulo, p.conta]));
                        saida.extend(s.fatos.into_iter().flat_map(|(a, b)| [a, b]));
                    }
                }
            }
        }
    }
    saida
}

/// Entradas que passam por todas as mensagens de erro e pelos passos especiais.
const ENTRADAS: &[&str] = &[
    "",
    "0",
    "1",
    "2",
    "7",
    "200",
    "300",
    "999",
    "1000",
    "1001",
    "1.5",
    "1,5",
    "-1",
    "x",
    "1e999",
    "1.2.3",
    ".",
    "a\u{200b}b",
    "1+",
    "(1",
    "1)",
    ")",
    ";",
    "1;2",
    "C(5)",
    "C 5",
    "ln(1;2)",
    "×2",
    "÷2",
    "^2",
    "!",
    "1 2",
    "2e3",
    "@",
    "foo",
    "Ans",
    "1/0",
    "0^−1",
    "(−2)^0.5",
    "√(−1)",
    "ln(0)",
    "(1.5)!",
    "(1+10^−30)!",
    "C(1.5;2)",
    "exp(−1000)",
    "exp(−1000)+1",
    "exp(1000)",
    "10^400",
    "exp(40)+2−exp(40)",
    "√(2)×√(3)−√(6)+1000",
    "1−Φ(8)",
    "Φ(2)",
    "ln(1+10^−20)",
    "10^30+√(2)",
    "exp(30)−exp(30.0000000000001)",
    "1.5×10^3",
    "−(2+3)",
    "5!",
    "A(5;2)",
    "CR(5;2)",
    "2^10÷3",
    "1+2+3+4+5+6+7+8+9+10+11+12+13+14+15",
    "10^20+1−10^20",
    "√(2)",
    "0.3^615",
    "exp(2)",
    "1/3",
];

#[test]
fn nada_em_portugues_na_versao_em_ingles() {
    // O detector funciona: em português ele acusa quase tudo.
    usar(Idioma::Portugues);
    assert!(textos(ENTRADAS).iter().filter(|t| em_portugues(t)).count() > 100);
    usar(Idioma::Ingles);
    let longo = "(".repeat(300) + "1";
    let comprido = "1+".repeat(3000) + "1";
    let mut entradas = ENTRADAS.to_vec();
    entradas.extend([longo.as_str(), comprido.as_str()]);
    let escapou: Vec<String> = textos(&entradas)
        .into_iter()
        .filter(|t| em_portugues(t))
        .collect();
    assert!(escapou.is_empty(), "{escapou:#?}");
}

#[test]
fn numeros_no_formato_do_ingles() {
    usar(Idioma::Ingles);
    assert_eq!(numero(1234.5, 10), "1234.5");
    assert_eq!(numero(-1.5e-9, 10), "−1.5e−9");
    assert_eq!(numero(0.001, 10), "0.001");
    assert_eq!(ler_numero("x", "2.5").unwrap(), 2.5);
    assert!(
        ler_numero("x", "1,000")
            .unwrap_err()
            .0
            .contains("thousands")
    );
    for valor in [0.1, -2.5, 1e-7, 1.5e300, f64::MAX, 5e-324, 123_456.789] {
        for tipo in [TipoCampo::Numero, TipoCampo::Texto] {
            let texto = para_campo(valor, tipo);
            assert!(!texto.contains(','), "{texto}");
        }
        assert_eq!(
            ler_numero("x", &para_campo(valor, TipoCampo::Numero)).unwrap(),
            valor
        );
    }
}

/// A mesma expressão, escrita em cada idioma, dá o mesmo número e o mesmo visor.
#[test]
fn as_duas_versoes_calculam_igual() {
    for texto in [
        "0,1+0,2−0,3",
        "C(5;2)×C(4;1)÷C(9;3)",
        "CR(4;3)+A(6;2)",
        "1−Φ(8)",
        "1,5×10^−7×3",
        "exp(1,25)÷ln(3,5)",
        "100!−100!+1",
        "√(2)^2−2",
        "0,3^615",
        "Ans×2,5",
    ] {
        usar(Idioma::Portugues);
        let pt = resolver(texto, Some(1.25)).unwrap();
        usar(Idioma::Ingles);
        let en = texto.replace(',', ".").replace(';', ",");
        let en = resolver(&en, Some(1.25)).unwrap();
        assert_eq!(pt.valor.to_bits(), en.valor.to_bits(), "{texto}");
        assert_eq!(en.texto(10).replace('.', ","), {
            usar(Idioma::Portugues);
            pt.texto(10)
        });
    }
    usar(Idioma::Ingles);
    // O ; também separa, para quem está acostumado.
    assert_eq!(resolver("C(60;6)", None).unwrap().valor, 50_063_860.0);
    assert!(resolver("1,000+1", None).is_err());
}
