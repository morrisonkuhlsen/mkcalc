//! Contrato de todos os modos: qualquer texto, em qualquer campo de qualquer
//! tecla, dá uma saída limpa ou um erro que o usuário entende.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::modo::{Entrada, Erro, Modo, Resultado, Saida, TipoCampo, modos};

const TEXTOS: [&str; 34] = [
    "",
    " ",
    "\t",
    "0",
    "−0",
    "1",
    "2",
    "199",
    "200",
    "201",
    "999",
    "1000",
    "1001",
    "−1",
    "-1",
    "2,5",
    "2.5",
    "5,",
    ",5",
    ",",
    "+−1",
    "1e3",
    "1e999",
    "−1e999",
    "1e−999",
    "4294967296",
    "18446744073709551616",
    "NaN",
    "inf",
    "abc",
    "1\t2",
    "٣",
    "1\n",
    "👩‍🔬",
];

/// Nada de valor não finito nem de nome do Rust. O que o usuário digitou volta
/// entre aspas curvas e não conta.
fn conferir_texto(texto: &str, contexto: &str) {
    let mut fora_das_aspas = String::new();
    let mut dentro = false;
    for c in texto.chars() {
        match c {
            '“' => dentro = true,
            '”' => dentro = false,
            _ if !dentro => fora_das_aspas.push(c),
            _ => {}
        }
    }
    for palavra in fora_das_aspas.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let proibida = [
            "nan",
            "inf",
            "infinity",
            "indefinido",
            "none",
            "err",
            "ok",
            "panic",
            "unwrap",
            "overflow",
            "parse",
            "invalid",
            "float",
            "f64",
            "u32",
            "u64",
            "i32",
            "usize",
            "string",
            "null",
            "error",
        ]
        .contains(&palavra.to_lowercase().as_str());
        assert!(!proibida, "“{palavra}” em {texto:?} ({contexto})");
    }
}

fn conferir_saida(saida: &Saida, contexto: &str) {
    assert!(!saida.linha.trim().is_empty(), "linha vazia ({contexto})");
    conferir_texto(&saida.linha, contexto);
    for passo in &saida.passos {
        assert!(
            !passo.titulo.is_empty() && !passo.conta.is_empty(),
            "{contexto}"
        );
        conferir_texto(&passo.titulo, contexto);
        conferir_texto(&passo.conta, contexto);
    }
    for (nome, valor) in &saida.fatos {
        assert!(!nome.is_empty() && !valor.is_empty(), "{contexto}");
        conferir_texto(nome, contexto);
        conferir_texto(valor, contexto);
    }
    match &saida.resultado {
        Resultado::Numero { texto, valor } => {
            assert!(!texto.is_empty(), "{contexto}");
            assert!(
                !texto.contains('-'),
                "sinal do teclado em {texto} ({contexto})"
            );
            conferir_texto(texto, contexto);
            assert!(valor.is_none_or(f64::is_finite), "{valor:?} ({contexto})");
            assert!(
                valor.is_none_or(|v| v != 0.0 || v.is_sign_positive()),
                "−0 ({contexto})"
            );
        }
        Resultado::Intervalo { de, ate } => {
            assert!(de.is_finite() && ate.is_finite() && de <= ate, "{contexto}");
        }
        Resultado::Matriz(linhas) => {
            assert!(
                linhas.iter().all(|l| l.len() == linhas[0].len()),
                "{contexto}"
            );
            assert!(linhas.iter().flatten().all(|v| v.is_finite()), "{contexto}");
        }
        Resultado::Texto(texto) => conferir_texto(texto, contexto),
    }
}

fn conferir(resultado: Result<Saida, Erro>, contexto: &str) {
    match resultado {
        Ok(saida) => conferir_saida(&saida, contexto),
        Err(Erro(mensagem)) => {
            assert!(
                mensagem.chars().count() > 10
                    && mensagem.starts_with(|c: char| c.is_uppercase() || "“√ΦnkaCAl".contains(c)),
                "mensagem {mensagem:?} ({contexto})"
            );
            assert!(!mensagem.ends_with('.'), "{mensagem:?}");
            conferir_texto(&mensagem, contexto);
        }
    }
}

fn entrada(modo: &dyn Modo, tecla: &str, textos: &[&str]) -> Entrada {
    Entrada {
        tecla: tecla.to_owned(),
        campos: modo
            .campos(tecla)
            .into_iter()
            .zip(textos)
            .map(|(campo, texto)| (campo.id, (*texto).to_owned()))
            .collect(),
        ..Entrada::default()
    }
}

/// Todas as combinações de textos de borda em até dois campos; com três, os
/// dois primeiros variam e o terceiro percorre alguns.
#[test]
fn bordas_em_toda_tecla() {
    for modo in modos() {
        for tecla in modo.teclas() {
            let campos = modo.campos(tecla.id).len();
            let segundos: &[&str] = if campos > 1 { &TEXTOS } else { &["0"] };
            let terceiros: &[&str] = if campos > 2 {
                &["", "0", "1", "1000", "−1"]
            } else {
                &["0"]
            };
            for a in TEXTOS {
                for b in segundos {
                    for c in terceiros {
                        let textos = &[a, *b, *c][..campos.min(3)];
                        let contexto = format!("{} {} {textos:?}", modo.id(), tecla.id);
                        conferir(modo.calcular(&entrada(&*modo, tecla.id, textos)), &contexto);
                    }
                }
            }
        }
    }
}

#[test]
fn campo_faltando_repetido_ou_desconhecido() {
    for modo in modos() {
        for tecla in modo.teclas() {
            let campos = modo.campos(tecla.id);
            for falta in 0..campos.len() {
                let mut e = Entrada {
                    tecla: tecla.id.to_owned(),
                    campos: campos
                        .iter()
                        .map(|c| (c.id.clone(), c.padrao.clone()))
                        .collect(),
                    ..Entrada::default()
                };
                e.campos.remove(falta);
                let contexto = format!("{} {} sem o campo {falta}", modo.id(), tecla.id);
                let resultado = modo.calcular(&e);
                assert!(resultado.is_err(), "{contexto}: {resultado:?}");
                conferir(resultado, &contexto);
                // Um campo de outra tecla não atrapalha nem substitui.
                e.campos
                    .push(("campo que não existe".to_owned(), "x".to_owned()));
                assert!(modo.calcular(&e).is_err(), "{contexto}");
            }
        }
    }
}

#[test]
fn tecla_que_nao_existe() {
    for modo in modos() {
        for tecla in ["", " ", "nada", "FAT", "fat ", "inf", "\u{0}"] {
            for campo in modo.campos(tecla) {
                assert!(!campo.id.is_empty());
            }
            let textos = ["5", "2", "1"];
            conferir(modo.calcular(&entrada(&*modo, tecla, &textos)), tecla);
            conferir(modo.calcular(&entrada(&*modo, tecla, &[])), tecla);
        }
    }
}

/// Lista e Ans que o modo não usa não mudam o resultado nem quebram.
#[test]
fn ans_e_lista_estranhos() {
    for modo in modos() {
        for tecla in modo.teclas() {
            let padroes: Vec<String> = modo
                .campos(tecla.id)
                .into_iter()
                .map(|c| c.padrao)
                .collect();
            let padroes: Vec<&str> = padroes.iter().map(String::as_str).collect();
            let limpa = entrada(&*modo, tecla.id, &padroes);
            let esperado = modo.calcular(&limpa).unwrap();
            for ans in [f64::NAN, f64::INFINITY, -0.0, f64::MAX, 5e-324] {
                let suja = Entrada {
                    ans: Some(ans),
                    lista: "NaN; inf\t\u{0}".to_owned(),
                    ..limpa.clone()
                };
                assert_eq!(modo.calcular(&suja).as_ref(), Ok(&esperado), "{}", tecla.id);
            }
        }
    }
}

#[test]
fn descricao_dos_modos_e_das_teclas() {
    for modo in modos() {
        for texto in [modo.titulo(), modo.resumo()] {
            assert!(!texto.trim().is_empty());
            conferir_texto(texto, modo.id());
        }
        assert!(!modo.teclas().is_empty());
        for tecla in modo.teclas() {
            assert!(!tecla.id.is_empty() && !tecla.rotulo.is_empty() && !tecla.nome.is_empty());
            let campos = modo.campos(tecla.id);
            assert!(!campos.is_empty(), "{} {}", modo.id(), tecla.id);
            for (i, campo) in campos.iter().enumerate() {
                assert!(!campo.rotulo.is_empty() && !campo.padrao.is_empty());
                assert!(campos[..i].iter().all(|c| c.id != campo.id), "id repetido");
                if campo.tipo == TipoCampo::Numero {
                    assert!(nucleo::formato::ler_numero("x", &campo.padrao).is_ok());
                }
            }
        }
    }
}
