//! Compara o núcleo com `referencia/*.tsv`, das fases 1 até a do arquivo FASE.
//! `CALC_FASE=2 cargo test` testa outra fase sem mexer no arquivo.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use nucleo::referencia;
use std::{fs, path::Path, path::PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn fase() -> u32 {
    std::env::var("CALC_FASE")
        .unwrap_or_else(|_| fs::read_to_string(raiz().join("FASE")).expect("arquivo FASE"))
        .trim()
        .parse()
        .expect("FASE precisa ser um número")
}

/// Linhas dos arquivos `fN_<tipo>.tsv` com N até a fase atual.
fn casos(tipo: &str) -> Vec<(String, Vec<String>)> {
    let mut saida = Vec::new();
    for n in 1..=fase() {
        let nome = format!("f{n}_{tipo}.tsv");
        let Ok(texto) = fs::read_to_string(raiz().join("referencia").join(&nome)) else {
            continue;
        };
        for (i, linha) in texto.lines().enumerate() {
            let campos = linha.split('\t').map(str::to_owned).collect();
            saida.push((format!("{nome}:{}", i + 1), campos));
        }
    }
    saida
}

fn numeros(texto: &str) -> Vec<f64> {
    texto
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect()
}

/// Erro relativo; absoluto só quando o esperado é zero.
fn perto(obtido: f64, esperado: f64, tol: f64) -> bool {
    let escala = if esperado == 0.0 { 1.0 } else { esperado.abs() };
    let folga = if esperado == 0.0 { tol.max(1e-12) } else { tol };
    obtido.is_finite() && (obtido - esperado).abs() <= folga * escala
}

fn conferir(tipo: &str, total: usize, falhas: &[String]) {
    println!("{tipo}: {} de {total} certos", total - falhas.len());
    assert!(
        falhas.is_empty(),
        "{} de {total} casos falharam em {tipo}:\n{}",
        falhas.len(),
        falhas
            .iter()
            .take(25)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn numerico() {
    let casos = casos("numerico");
    let mut falhas = Vec::new();
    for (onde, c) in &casos {
        let (args, esperado, tol) = (numeros(&c[1]), numeros(&c[2]), c[3].parse().unwrap());
        let motivo = match referencia::numerico(&c[0], &args) {
            None => "não implementada".to_owned(),
            Some(Err(e)) => format!("deu erro: {e}"),
            Some(Ok(v))
                if v.len() == esperado.len()
                    && v.iter().zip(&esperado).all(|(a, b)| perto(*a, *b, tol)) =>
            {
                continue;
            }
            Some(Ok(v)) => format!("obtido {v:?}, esperado {esperado:?}, tolerância {tol:e}"),
        };
        falhas.push(format!("  {onde} {}({}) {motivo}", c[0], c[1]));
    }
    conferir("numerico", casos.len(), &falhas);
}

#[test]
fn exato() {
    let casos = casos("exato");
    let mut falhas = Vec::new();
    for (onde, c) in &casos {
        let args: Vec<u32> = c[1]
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        let motivo = match referencia::exato(&c[0], &args) {
            None => "não implementada".to_owned(),
            Some(Err(e)) => format!("deu erro: {e}"),
            Some(Ok(v)) if v == c[2] => continue,
            Some(Ok(v)) => format!("obtido {v}, esperado {}", c[2]),
        };
        falhas.push(format!(
            "  {onde} {}({}) {}",
            c[0],
            c[1],
            motivo.chars().take(160).collect::<String>()
        ));
    }
    conferir("exato", casos.len(), &falhas);
}

#[test]
fn expressao() {
    let casos = casos("expressao");
    let mut falhas = Vec::new();
    for (onde, c) in &casos {
        let motivo = match (referencia::expressao(&c[0]), c[1].as_str()) {
            (None, _) => "não implementada".to_owned(),
            (Some(Err(_)), "ERRO") => continue,
            (Some(Ok(v)), "ERRO") => format!("deveria dar erro, deu {v}"),
            (Some(Err(e)), _) => format!("deu erro: {e}"),
            (Some(Ok(v)), esperado) => {
                if perto(v, esperado.parse().unwrap(), c[2].parse().unwrap()) {
                    continue;
                }
                format!("obtido {v}, esperado {esperado}")
            }
        };
        falhas.push(format!("  {onde} '{}' {motivo}", c[0]));
    }
    conferir("expressao", casos.len(), &falhas);
}
