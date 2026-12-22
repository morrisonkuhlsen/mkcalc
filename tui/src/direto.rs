//! Uma conta na linha de comando: escreve o resultado e sai, sem abrir a tela.

use std::io::{self, BufRead, Write};

use comum::estado::{em_texto, para_colar};
use nucleo::idioma::frase;
use nucleo::modo::{Entrada, Erro, Modo, Resultado, Saida};
use nucleo::modos::expressao::Expressao;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Formato {
    pub passos: bool,
    pub json: bool,
}

/// Devolve se deu tudo certo.
pub fn uma(
    texto: &str,
    formato: Formato,
    saida: &mut impl Write,
    erros: &mut impl Write,
) -> io::Result<bool> {
    match calcula(texto) {
        Ok(conta) => {
            if formato.json {
                escreve_json(saida, texto, &conta)?;
            } else {
                escreve(saida, &conta, formato.passos)?;
            }
            Ok(true)
        }
        Err(e) => {
            writeln!(erros, "termical: {e}")?;
            Ok(false)
        }
    }
}

/// Uma conta por linha. Um erro não impede as linhas seguintes.
pub fn varias(
    entrada: impl BufRead,
    formato: Formato,
    saida: &mut impl Write,
    erros: &mut impl Write,
) -> io::Result<bool> {
    let mut certo = true;
    let mut houve = false;
    for linha in entrada.lines() {
        let linha = linha?;
        // O PowerShell começa o que manda com a marca de ordem dos bytes.
        let linha = linha.trim_start_matches('\u{feff}').trim();
        if !linha.is_empty() {
            houve = true;
            certo &= uma(linha, formato, saida, erros)?;
        }
    }
    if !houve {
        return uma("", formato, saida, erros);
    }
    Ok(certo)
}

fn calcula(texto: &str) -> Result<Saida, Erro> {
    let campos = Expressao.campos("").into_iter();
    Expressao.calcular(&Entrada {
        campos: campos.map(|c| (c.id, texto.to_owned())).collect(),
        ..Entrada::default()
    })
}

/// O resultado fica na última linha, fácil de separar dos passos.
fn escreve(saida: &mut impl Write, conta: &Saida, passos: bool) -> io::Result<()> {
    if passos {
        for (i, passo) in conta.passos.iter().enumerate() {
            writeln!(saida, "{}. {}", i + 1, passo.titulo)?;
            for linha in passo.conta.lines() {
                writeln!(saida, "   {linha}")?;
            }
        }
        for (nome, valor) in &conta.fatos {
            writeln!(saida, "{nome}: {valor}")?;
        }
        write!(saida, "{}: ", frase("Resultado", "Result"))?;
    }
    writeln!(saida, "{}", para_colar(&em_texto(&conta.resultado)))
}

/// Um objeto por linha. As chaves são em inglês nos dois idiomas, para um script
/// não depender do idioma de quem o roda.
fn escreve_json(saida: &mut impl Write, texto: &str, conta: &Saida) -> io::Result<()> {
    let valor = match conta.resultado {
        // O `{:?}` de um f64 finito é um número de JSON; o `{}` escreveria 1e300
        // com trezentos zeros.
        Resultado::Numero { valor: Some(v), .. } if v.is_finite() => format!("{v:?}"),
        _ => "null".to_owned(),
    };
    let passos: Vec<String> = conta
        .passos
        .iter()
        .map(|p| {
            format!(
                "{{\"title\":{},\"calculation\":{}}}",
                aspas(&p.titulo),
                aspas(&p.conta)
            )
        })
        .collect();
    writeln!(
        saida,
        "{{\"expression\":{},\"text\":{},\"value\":{valor},\"steps\":[{}]}}",
        aspas(texto),
        aspas(&para_colar(&em_texto(&conta.resultado))),
        passos.join(",")
    )
}

/// RFC 8259, seção 7.
fn aspas(texto: &str) -> String {
    let mut saida = String::from("\"");
    for c in texto.chars() {
        match c {
            '"' | '\\' => saida.extend(['\\', c]),
            c if c < ' ' => saida.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

#[cfg(test)]
mod testes {
    use super::*;
    use comum::idioma::{Idioma, usar};

    const SIMPLES: Formato = Formato {
        passos: false,
        json: false,
    };

    fn roda(entrada: &str, formato: Formato) -> (bool, String, String) {
        let (mut saida, mut erros) = (Vec::new(), Vec::new());
        let certo = varias(entrada.as_bytes(), formato, &mut saida, &mut erros).unwrap();
        let texto = |v| String::from_utf8(v).unwrap();
        (certo, texto(saida), texto(erros))
    }

    #[test]
    fn exemplos_da_ajuda() {
        usar(Idioma::Ingles);
        for (conta, esperado) in [
            ("C(52,5)", "2598960\n"),
            ("0.1+0.2-0.3", "0\n"),
            ("1-phi(8)", "6.220960574e-16\n"),
            ("-1+2", "1\n"),
            ("-3", "-3\n"),
            ("\u{feff}1+1\r\n", "2\n"),
            ("1+1\n\n2+2\n", "2\n4\n"),
        ] {
            let certo = (true, esperado.to_owned(), String::new());
            assert_eq!(roda(conta, SIMPLES), certo, "{conta}");
        }
        usar(Idioma::Portugues);
        assert_eq!(roda("C(5;2)/4", SIMPLES).1, "2,5\n");
    }

    #[test]
    fn erro_vai_para_a_outra_saida_e_nao_para_as_linhas() {
        usar(Idioma::Ingles);
        let (certo, saida, erros) = roda("1/0\n2+2", SIMPLES);
        assert!(!certo);
        assert_eq!(saida, "4\n");
        assert!(erros.starts_with("termical: ") && erros.lines().count() == 1);
        for vazio in ["", "\n \n"] {
            assert_eq!(
                roda(vazio, SIMPLES),
                (
                    false,
                    String::new(),
                    "termical: Type an expression\n".to_owned()
                )
            );
        }
        // Erro no meio do JSON também não suja a saída.
        let json = Formato {
            json: true,
            ..SIMPLES
        };
        assert_eq!(roda("1/0", json).1, "");
    }

    #[test]
    fn passos_e_resultado_na_ultima_linha() {
        usar(Idioma::Ingles);
        let passos = Formato {
            passos: true,
            ..SIMPLES
        };
        let (_, saida, _) = roda("C(60,6)/7", passos);
        assert!(saida.starts_with("1. "), "{saida}");
        assert!(saida.contains("\n2. "), "{saida}");
        assert!(saida.lines().last().unwrap().starts_with("Result: "));
    }

    #[test]
    fn json_com_valor_texto_e_passos() {
        usar(Idioma::Ingles);
        let json = Formato {
            json: true,
            ..SIMPLES
        };
        let (_, saida, _) = roda("1-Φ(8)\n10^-400", json);
        let linhas: Vec<&str> = saida.lines().collect();
        assert_eq!(linhas.len(), 2);
        assert!(linhas[0].starts_with(
            "{\"expression\":\"1-Φ(8)\",\"text\":\"6.220960574e-16\",\"value\":6.2209605742"
        ));
        assert!(linhas[0].contains("\"steps\":[{\"title\":\"") && linhas[0].ends_with("\"}]}"));
        assert!(linhas[1].contains("\"text\":\"1e-400\",\"value\":null"));
        assert_eq!(aspas("a\"b\\c\n\t"), r#""a\"b\\c\u000a\u0009""#);
    }
}
