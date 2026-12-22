//! Contagem exata: fatorial, arranjo, combinação e parentes.

use std::ops::RangeInclusive;

use crate::combinatoria;
use crate::formato::{ler_numero, milhar};
use crate::idioma::{frase, marca_decimal};
use crate::inteiro::Inteiro;
use crate::modo::{Acao, Campo, Entrada, Erro, Modo, Passo, Resultado, Saida, Tecla, TipoCampo};

/// Acima disto o painel mostra só a quantidade de dígitos.
const MAIS_DIGITOS_NO_PAINEL: usize = 320;
/// Acima disto o visor passa para potência de dez.
const MAIS_DIGITOS_NO_VISOR: usize = 10;
const CASAS_NO_VISOR: usize = 6;

pub struct Contagem;

const fn escolhe(id: &'static str, rotulo: &'static str, nome: &'static str) -> Tecla {
    Tecla {
        id,
        rotulo,
        nome,
        acao: Acao::Escolhe,
    }
}

const fn teclas(ingles: bool) -> [Tecla; 11] {
    const fn t(
        ingles: bool,
        id: &'static str,
        rotulos: [&'static str; 2],
        nomes: [&'static str; 2],
    ) -> Tecla {
        let i = ingles as usize;
        escolhe(id, rotulos[i], nomes[i])
    }
    let i = ingles;
    [
        t(i, "fat", ["n!", "n!"], ["Fatorial", "Factorial"]),
        t(
            i,
            "ate",
            ["n·…·m", "n·…·m"],
            ["Fatorial até um número", "Factorial down to a number"],
        ),
        t(
            i,
            "arr",
            ["A(n;k)", "A(n,k)"],
            ["Arranjo", "Arrangement (k-permutation)"],
        ),
        t(
            i,
            "comb",
            ["C(n;k)", "C(n,k)"],
            ["Combinação", "Combination"],
        ),
        t(
            i,
            "rep",
            ["CR(n;k)", "CR(n,k)"],
            ["Combinação com repetição", "Combination with repetition"],
        ),
        t(
            i,
            "pot",
            ["nᵏ", "nᵏ"],
            ["Arranjo com repetição", "Arrangement with repetition"],
        ),
        t(
            i,
            "circ",
            ["Circ.", "Circ."],
            ["Permutação circular", "Circular permutation"],
        ),
        t(
            i,
            "pr",
            ["n!/a!b!", "n!/a!b!"],
            ["Permutação com repetição", "Permutation with repetition"],
        ),
        t(i, "des", ["!n", "!n"], ["Desarranjo", "Derangement"]),
        t(
            i,
            "sti",
            ["S(n;k)", "S(n,k)"],
            ["Stirling de 2ª espécie", "Stirling, second kind"],
        ),
        t(
            i,
            "cat",
            ["Catalan", "Catalan"],
            ["Número de Catalan", "Catalan number"],
        ),
    ]
}

const TECLAS: [Tecla; 11] = teclas(false);
const TECLAS_INGLES: [Tecla; 11] = teclas(true);

/// Id, rótulo e valor inicial de cada campo da tecla.
fn descricao(tecla: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match tecla {
        "fat" | "circ" | "des" | "cat" => &[("n", "n", "5")],
        "pr" => frase(
            &[
                ("r1", "repete a", "2"),
                ("r2", "repete b", "3"),
                ("r3", "repete c", "1"),
            ],
            &[
                ("r1", "repeats a", "2"),
                ("r2", "repeats b", "3"),
                ("r3", "repeats c", "1"),
            ],
        ),
        "ate" => frase(
            &[("n", "n", "5"), ("m", "até", "3")],
            &[("n", "n", "5"), ("m", "down to", "3")],
        ),
        _ => &[("n", "n", "5"), ("k", "k", "2")],
    }
}

impl Modo for Contagem {
    fn id(&self) -> &'static str {
        "cont"
    }

    fn titulo(&self) -> &'static str {
        frase("Contagem", "Counting")
    }

    fn resumo(&self) -> &'static str {
        frase(
            "Fatorial, combinação, arranjo",
            "Factorial, combination, arrangement",
        )
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    fn campos(&self, tecla: &str) -> Vec<Campo> {
        descricao(tecla)
            .iter()
            .map(|(id, rotulo, padrao)| Campo {
                id: (*id).to_owned(),
                rotulo: (*rotulo).to_owned(),
                padrao: (*padrao).to_owned(),
                tipo: TipoCampo::Numero,
            })
            .collect()
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let valores = descricao(&entrada.tecla)
            .iter()
            .map(|(id, rotulo, _)| {
                let faixa = faixa(&entrada.tecla, id);
                let texto = entrada.campos.iter().find(|(campo, _)| campo == id);
                ler_natural(rotulo, &faixa, texto.map_or("", |(_, texto)| texto))
            })
            .collect::<Result<Vec<u32>, Erro>>()?;
        let conta = match valores[..] {
            [n] => com_um(&entrada.tecla, n)?,
            [n, k] => com_dois(&entrada.tecla, n, k)?,
            [a, b, c] => com_repeticao(a, b, c)?,
            _ => return Err(sem_tecla()),
        };
        Ok(montar(conta))
    }
}

/// Valores que o campo aceita. São os limites de `combinatoria`, ditos já na
/// primeira mensagem para ninguém corrigir duas vezes.
fn faixa(tecla: &str, campo: &str) -> RangeInclusive<u32> {
    match (tecla, campo) {
        ("circ" | "ate", _) => 1..=1000,
        ("sti", "n") => 0..=200,
        _ => 0..=1000,
    }
}

fn sem_tecla() -> Erro {
    Erro(
        frase(
            "Escolha uma das contas do teclado",
            "Choose one of the functions",
        )
        .to_owned(),
    )
}

fn ler_natural(rotulo: &str, faixa: &RangeInclusive<u32>, texto: &str) -> Result<u32, Erro> {
    let valor = ler_numero(rotulo, texto)?;
    // Olha o texto, porque 4,99999999999999999999 já vira 5 em `f64`.
    let decimais = texto
        .trim()
        .split_once(marca_decimal())
        .map_or("", |(_, d)| d);
    let inteiro = !texto.contains('e') && decimais.bytes().all(|b| b == b'0');
    let (menor, maior) = (*faixa.start(), *faixa.end());
    if inteiro && (f64::from(menor)..=f64::from(maior)).contains(&valor) {
        // A faixa já foi conferida: a conversão não corta nada.
        Ok(valor as u32)
    } else {
        Err(Erro(frase(
            format!("O campo “{rotulo}” pede um inteiro de {menor} a {maior}"),
            format!("The field “{rotulo}” takes an integer from {menor} to {maior}"),
        )))
    }
}

struct Conta {
    linha: String,
    valor: Inteiro,
    passos: Vec<Passo>,
}

fn passo(titulo: &str, conta: impl Into<String>) -> Passo {
    Passo {
        titulo: titulo.to_owned(),
        conta: conta.into(),
    }
}

fn com_um(tecla: &str, n: u32) -> Result<Conta, Erro> {
    let (valor, linha, passo) = match tecla {
        "fat" => (
            combinatoria::fatorial(n)?,
            format!("{n}!"),
            passo(
                frase("Multiplique de n até 1", "Multiply from n down to 1"),
                if n == 0 {
                    frase("0! = 1 por definição", "0! = 1 by definition").to_owned()
                } else {
                    fatores(n, n)
                },
            ),
        ),
        "circ" => (
            combinatoria::circular(n)?,
            format!("({n} − 1)!"),
            passo(
                frase(
                    "Fixe um elemento e permute o resto",
                    "Fix one element and permute the rest",
                ),
                format!("{}!", n.saturating_sub(1)),
            ),
        ),
        "des" => (
            combinatoria::desarranjo(n)?,
            format!("!{n}"),
            passo(
                frase(
                    "Conte as trocas sem ninguém no próprio lugar",
                    "Count the orderings with no one in their own place",
                ),
                match n {
                    0 => frase("!0 = 1 por definição", "!0 = 1 by definition"),
                    1 => frase(
                        "!1 = 0: um elemento só não tem para onde ir",
                        "!1 = 0: a single element has nowhere to go",
                    ),
                    _ => "!n = (n − 1) · (!(n−1) + !(n−2))",
                },
            ),
        ),
        "cat" => (
            combinatoria::catalan(n)?,
            format!("Cat({n})"),
            passo(
                frase("Use a fórmula", "Use the formula"),
                frase(
                    format!("C(2n; n) / (n + 1) = C({}; {n}) / {}", 2 * n, n + 1),
                    format!("C(2n, n) / (n + 1) = C({}, {n}) / {}", 2 * n, n + 1),
                ),
            ),
        ),
        _ => return Err(sem_tecla()),
    };
    Ok(Conta {
        linha,
        valor,
        passos: vec![passo],
    })
}

fn com_dois(tecla: &str, n: u32, k: u32) -> Result<Conta, Erro> {
    let conta = |valor, linha, passos| Conta {
        linha,
        valor,
        passos,
    };
    Ok(match tecla {
        "ate" => {
            if k > n {
                return Err(Erro(
                    frase(
                        "“até” é maior que n: troque os dois valores",
                        "“down to” is greater than n: swap the two values",
                    )
                    .to_owned(),
                ));
            }
            let quantos = n - k + 1;
            conta(
                combinatoria::fatorial_ate(n, k)?,
                fatores(n, quantos),
                vec![
                    passo(
                        frase(
                            "Multiplique de n até o número escolhido",
                            "Multiply from n down to the chosen number",
                        ),
                        fatores(n, quantos),
                    ),
                    passo(
                        frase(
                            "É o fatorial sem os fatores menores",
                            "It is the factorial without the smaller factors",
                        ),
                        frase(
                            format!("{n}! / {}! = A({n}; {quantos})", k - 1),
                            format!("{n}! / {}! = A({n}, {quantos})", k - 1),
                        ),
                    ),
                ],
            )
        }
        "arr" => conta(
            combinatoria::arranjo(n, k)?,
            frase(format!("A({n}; {k})"), format!("A({n}, {k})")),
            vec![
                passo(
                    frase(
                        "A ordem importa e não repete",
                        "Order matters, no repetition",
                    ),
                    "n! / (n − k)!",
                ),
                cancelar(n, k, fatores(n, k)),
            ],
        ),
        "comb" => conta(
            combinatoria::combinacao(n, k)?,
            frase(format!("C({n}; {k})"), format!("C({n}, {k})")),
            vec![
                passo(
                    frase(
                        "A ordem não importa e não repete",
                        "Order does not matter, no repetition",
                    ),
                    "n! / (k! · (n − k)!)",
                ),
                cancelar(n, k, format!("({}) / {k}!", fatores(n, k))),
            ],
        ),
        "rep" => {
            let valor = combinatoria::combinacao_repeticao(n, k)?;
            if n + k == 0 {
                // n + k − 1 seria negativo.
                let escolha = passo(
                    frase("Escolha nada entre nada", "Choose nothing out of nothing"),
                    frase(
                        "CR(0; 0) = 1: há um jeito só",
                        "CR(0, 0) = 1: there is only one way",
                    ),
                );
                return Ok(conta(
                    valor,
                    frase("CR(0; 0)", "CR(0, 0)").to_owned(),
                    vec![escolha],
                ));
            }
            let total = n + k - 1;
            conta(
                valor,
                frase(format!("CR({n}; {k})"), format!("CR({n}, {k})")),
                vec![
                    passo(
                        frase(
                            "A ordem não importa e pode repetir",
                            "Order does not matter, repetition allowed",
                        ),
                        frase(
                            format!("C(n + k − 1; k) = C({total}; {k})"),
                            format!("C(n + k − 1, k) = C({total}, {k})"),
                        ),
                    ),
                    cancelar(total, k, format!("({}) / {k}!", fatores(total, k))),
                ],
            )
        }
        "pot" => conta(
            combinatoria::potencia(n, k)?,
            format!("{n}^{k}"),
            vec![passo(
                frase(
                    "A ordem importa e pode repetir",
                    "Order matters, repetition allowed",
                ),
                if n == 0 && k == 0 {
                    frase(
                        "nᵏ = 0^0, que vale 1 por convenção",
                        "nᵏ = 0^0, which is 1 by convention",
                    )
                    .to_owned()
                } else {
                    format!("nᵏ = {n}^{k}")
                },
            )],
        ),
        "sti" => conta(
            combinatoria::stirling2(n, k)?,
            frase(format!("S({n}; {k})"), format!("S({n}, {k})")),
            vec![if k > n {
                sem_escolha()
            } else {
                passo(
                    frase(
                        "Conte as partições em k grupos não vazios",
                        "Count the partitions into k non-empty groups",
                    ),
                    frase(
                        "S(n; k) = k · S(n−1; k) + S(n−1; k−1)",
                        "S(n, k) = k · S(n−1, k) + S(n−1, k−1)",
                    ),
                )
            }],
        ),
        _ => return Err(sem_tecla()),
    })
}

fn com_repeticao(a: u32, b: u32, c: u32) -> Result<Conta, Erro> {
    let valor = combinatoria::permutacao_repeticao(a, b, c)?;
    let total = a + b + c;
    let linha = format!("{total}! / ({a}! · {b}! · {c}!)");
    Ok(Conta {
        valor,
        passos: vec![
            passo(
                frase("Some as repetições", "Add up the repetitions"),
                format!("{a} + {b} + {c} = {total}"),
            ),
            passo(
                frase(
                    "Divida pelas trocas entre iguais",
                    "Divide by the swaps between equals",
                ),
                linha.clone(),
            ),
        ],
        linha,
    })
}

fn cancelar(n: u32, k: u32, conta: String) -> Passo {
    if k > n {
        sem_escolha()
    } else {
        passo(
            frase(
                "Cancele os fatores repetidos",
                "Cancel the repeated factors",
            ),
            conta,
        )
    }
}

fn sem_escolha() -> Passo {
    passo(
        frase("Compare k com n", "Compare k with n"),
        frase(
            "k é maior que n: não há como escolher",
            "k is greater than n: there is no way to choose",
        ),
    )
}

/// `n · (n − 1) · …`, com `quantos` fatores. Só chame com `quantos` até `n`,
/// ou descarte o texto.
fn fatores(n: u32, quantos: u32) -> String {
    let fator = |i: u32| n.saturating_sub(i).to_string();
    match quantos {
        0 => "1".to_owned(),
        1..=6 => (0..quantos).map(fator).collect::<Vec<_>>().join(" · "),
        _ => format!(
            "{} · {} · {} · … · {}",
            fator(0),
            fator(1),
            fator(2),
            fator(quantos - 1)
        ),
    }
}

fn montar(conta: Conta) -> Saida {
    let Conta {
        linha,
        valor,
        mut passos,
    } = conta;
    let digitos = valor.digitos();
    passos.push(passo(
        frase("Resultado exato", "Exact result"),
        if digitos <= MAIS_DIGITOS_NO_PAINEL {
            milhar(&valor.to_string())
        } else {
            frase(
                format!("Número com {digitos} dígitos"),
                format!("A number with {digitos} digits"),
            )
        },
    ));
    let texto = if digitos <= MAIS_DIGITOS_NO_VISOR {
        milhar(&valor.to_string())
    } else {
        let (mantissa, expoente) = valor.cientifica(CASAS_NO_VISOR);
        let mantissa = if mantissa.contains(',') {
            mantissa.trim_end_matches('0').trim_end_matches(',')
        } else {
            &mantissa
        };
        format!("{mantissa}e{expoente}").replace(',', &marca_decimal().to_string())
    };
    Saida {
        linha,
        resultado: Resultado::Numero {
            texto,
            valor: valor.para_f64(),
        },
        passos,
        fatos: Vec::new(),
        grafico: None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn calcular(tecla: &str, valores: &[&str]) -> Result<Saida, Erro> {
        let campos = Contagem
            .campos(tecla)
            .into_iter()
            .zip(valores)
            .map(|(campo, valor)| (campo.id, (*valor).to_owned()))
            .collect();
        Contagem.calcular(&Entrada {
            tecla: tecla.to_owned(),
            campos,
            ..Entrada::default()
        })
    }

    fn visor(saida: &Saida) -> (&str, Option<f64>) {
        match &saida.resultado {
            Resultado::Numero { texto, valor } => (texto, *valor),
            outro => panic!("{outro:?}"),
        }
    }

    fn contas(saida: &Saida) -> Vec<&str> {
        saida.passos.iter().map(|p| p.conta.as_str()).collect()
    }

    #[test]
    fn mega_sena() {
        let saida = calcular("comb", &["60", "6"]).unwrap();
        assert_eq!(saida.linha, "C(60; 6)");
        assert_eq!(visor(&saida), ("50.063.860", Some(50_063_860.0)));
        assert_eq!(
            contas(&saida),
            [
                "n! / (k! · (n − k)!)",
                "(60 · 59 · 58 · 57 · 56 · 55) / 6!",
                "50.063.860"
            ]
        );
    }

    #[test]
    fn fatorial_que_para_antes_do_um() {
        let saida = calcular("ate", &["60", "55"]).unwrap();
        assert_eq!(saida.linha, "60 · 59 · 58 · 57 · 56 · 55");
        assert_eq!(visor(&saida), ("3,604598e10", Some(36_045_979_200.0)));
        assert_eq!(
            contas(&saida),
            [
                "60 · 59 · 58 · 57 · 56 · 55",
                "60! / 54! = A(60; 6)",
                "36.045.979.200"
            ]
        );
        for (valores, esperado) in [
            (["5", "1"], "120"),
            (["7", "7"], "7"),
            (["1", "1"], "1"),
            (["1000", "999"], "999.000"),
        ] {
            assert_eq!(visor(&calcular("ate", &valores).unwrap()).0, esperado);
        }
        for (valores, parte) in [
            (["55", "60"], "troque os dois"),
            (["5", "0"], "“até” pede um inteiro de 1 a 1000"),
            (["0", "1"], "“n” pede um inteiro de 1 a 1000"),
        ] {
            let erro = calcular("ate", &valores).unwrap_err().0;
            assert!(erro.contains(parte), "{valores:?}: {erro}");
        }
    }

    #[test]
    fn padroes_de_cada_tecla() {
        for (tecla, esperado) in [
            ("fat", "120"),
            ("ate", "60"),
            ("arr", "20"),
            ("comb", "10"),
            ("rep", "15"),
            ("pot", "25"),
            ("circ", "24"),
            ("pr", "60"),
            ("des", "44"),
            ("sti", "15"),
            ("cat", "42"),
        ] {
            let campos = Contagem.campos(tecla);
            let padroes: Vec<&str> = campos.iter().map(|c| c.padrao.as_str()).collect();
            let saida = calcular(tecla, &padroes).unwrap();
            assert_eq!(visor(&saida).0, esperado, "{tecla}");
            assert_eq!(contas(&saida).last(), Some(&esperado), "{tecla}");
        }
        assert_eq!(Contagem.teclas().len(), 11);
    }

    #[test]
    fn numeros_longos() {
        let saida = calcular("fat", &["1000"]).unwrap();
        assert_eq!(visor(&saida), ("4,023873e2567", None));
        assert_eq!(contas(&saida)[0], "1000 · 999 · 998 · … · 1");
        assert_eq!(contas(&saida)[1], "Número com 2568 dígitos");

        let saida = calcular("pot", &["1000", "1000"]).unwrap();
        assert_eq!(visor(&saida), ("1e3000", None));

        // 10 dígitos cabem no visor; 11, não.
        assert_eq!(
            visor(&calcular("pot", &["10", "9"]).unwrap()).0,
            "1.000.000.000"
        );
        assert_eq!(visor(&calcular("pot", &["10", "10"]).unwrap()).0, "1e10");
        // 320 dígitos ainda aparecem por inteiro.
        let saida = calcular("pot", &["10", "319"]).unwrap();
        assert!(contas(&saida)[1].starts_with("10.000.000."));
        let saida = calcular("pot", &["10", "320"]).unwrap();
        assert_eq!(contas(&saida)[1], "Número com 321 dígitos");
    }

    #[test]
    fn bordas() {
        for (tecla, valores, esperado, trecho) in [
            ("fat", &["0"][..], "1", "por definição"),
            ("comb", &["3", "5"], "0", "k é maior que n"),
            ("arr", &["3", "5"], "0", "k é maior que n"),
            ("sti", &["3", "5"], "0", "k é maior que n"),
            ("comb", &["5", "0"], "1", "(1) / 0!"),
            ("pot", &["0", "0"], "1", "convenção"),
            ("circ", &["1"], "1", "0!"),
            ("fat", &["5,00"], "120", "5 · 4"),
            ("rep", &["0", "0"], "1", "CR(0; 0) = 1"),
            ("rep", &["0", "5"], "0", "C(4; 5)"),
            ("des", &["1"], "0", "!1 = 0"),
            ("pr", &["0", "0", "0"], "1", "0! / (0! · 0! · 0!)"),
        ] {
            let saida = calcular(tecla, valores).unwrap();
            assert_eq!(visor(&saida).0, esperado, "{tecla} {valores:?}");
            assert!(
                contas(&saida).iter().any(|c| c.contains(trecho)),
                "{tecla} {valores:?}: {:?}",
                contas(&saida)
            );
        }
    }

    #[test]
    fn entradas_que_nao_servem() {
        for (tecla, valores, parte) in [
            ("fat", &["2,5"][..], "inteiro de 0 a 1000"),
            ("fat", &["−1"], "inteiro de 0 a 1000"),
            ("fat", &["1001"], "inteiro de 0 a 1000"),
            ("fat", &["4,99999999999999999999"], "inteiro de 0 a 1000"),
            ("circ", &["0"], "inteiro de 1 a 1000"),
            ("sti", &["201", "3"], "inteiro de 0 a 200"),
            ("fat", &[""], "Preencha"),
            ("comb", &["5"], "“k”"),
            ("pr", &["2", "x", "1"], "repete b"),
        ] {
            let erro = calcular(tecla, valores).unwrap_err().0;
            assert!(erro.contains(parte), "{tecla} {valores:?}: {erro}");
        }
        // O limite da soma vem da combinatória.
        assert!(calcular("pr", &["500", "500", "1"]).is_err());
        assert!(calcular("nada", &["1", "2"]).is_err());
        assert!(Contagem.calcular(&Entrada::default()).is_err());
    }
}
