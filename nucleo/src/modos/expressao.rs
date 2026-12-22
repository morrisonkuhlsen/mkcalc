//! Expressão: conta livre, com as funções de contagem e a normal.

use crate::expressao::{com_simbolos, resolver};
use crate::formato::ALGARISMOS_VISOR;
use crate::idioma::{frase, separador};
use crate::modo::{Acao, Campo, Entrada, Erro, Modo, Passo, Resultado, Saida, Tecla, TipoCampo};

const CAMPO: &str = "ex";
const PADRAO: &str = "C(5;2)×C(4;1)÷C(9;3)";
const MAIS_PASSOS: usize = 12;

pub struct Expressao;

/// Nome por extenso nos dois idiomas.
struct Nomes(&'static str, &'static str);

const fn insere(
    id: &'static str,
    texto: &'static str,
    rotulo: &'static str,
    nome: &'static str,
) -> Tecla {
    Tecla {
        id,
        rotulo,
        nome,
        acao: Acao::Insere(texto),
    }
}

const fn teclas(ingles: bool) -> [Tecla; 19] {
    const fn t(
        ingles: bool,
        id: &'static str,
        texto: &'static str,
        rotulo: &'static str,
        nome: Nomes,
    ) -> Tecla {
        insere(id, texto, rotulo, if ingles { nome.1 } else { nome.0 })
    }
    let i = ingles;
    let separa = if i { "," } else { ";" };
    [
        t(i, "mais", "+", "+", Nomes("Somar", "Add")),
        t(
            i,
            "menos",
            "−",
            "−",
            Nomes("Subtrair ou trocar o sinal", "Subtract or change sign"),
        ),
        t(i, "vezes", "×", "×", Nomes("Vezes", "Times")),
        t(i, "dividir", "÷", "÷", Nomes("Dividir", "Divide")),
        t(i, "potencia", "^", "^", Nomes("Potência", "Power")),
        t(
            i,
            "abre",
            "(",
            "(",
            Nomes("Abrir parêntese", "Open parenthesis"),
        ),
        t(
            i,
            "fecha",
            ")",
            ")",
            Nomes("Fechar parêntese", "Close parenthesis"),
        ),
        t(
            i,
            "separador",
            separa,
            separa,
            Nomes("Separador", "Separator"),
        ),
        t(i, "fatorial", "!", "!", Nomes("Fatorial", "Factorial")),
        t(i, "raiz", "√(", "√", Nomes("Raiz quadrada", "Square root")),
        t(
            i,
            "comb",
            "C(",
            if i { "C(n,k)" } else { "C(n;k)" },
            Nomes("Combinação", "Combination"),
        ),
        t(
            i,
            "arr",
            "A(",
            if i { "A(n,k)" } else { "A(n;k)" },
            Nomes("Arranjo", "Arrangement (k-permutation)"),
        ),
        t(
            i,
            "rep",
            "CR(",
            if i { "CR(n,k)" } else { "CR(n;k)" },
            Nomes("Combinação com repetição", "Combination with repetition"),
        ),
        t(
            i,
            "phi",
            "Φ(",
            "Φ",
            Nomes("Acumulada da normal padrão", "Standard normal CDF"),
        ),
        t(
            i,
            "ln",
            "ln(",
            "ln",
            Nomes("Logaritmo natural", "Natural logarithm"),
        ),
        t(i, "exp", "exp(", "exp", Nomes("Exponencial", "Exponential")),
        t(i, "pi", "π", "π", Nomes("Número pi", "The number pi")),
        t(i, "e", "e", "e", Nomes("Número e", "The number e")),
        t(
            i,
            "ans",
            "Ans",
            "Ans",
            Nomes("Último resultado guardado", "Last saved result"),
        ),
    ]
}

const TECLAS: [Tecla; 19] = teclas(false);
const TECLAS_INGLES: [Tecla; 19] = teclas(true);

impl Modo for Expressao {
    fn id(&self) -> &'static str {
        "expr"
    }

    fn titulo(&self) -> &'static str {
        frase("Expressão", "Expression")
    }

    fn resumo(&self) -> &'static str {
        frase(
            "Conta livre com + − × ÷ e funções",
            "Free calculation with + − × ÷ and functions",
        )
    }

    fn teclas(&self) -> &'static [Tecla] {
        frase(&TECLAS, &TECLAS_INGLES)
    }

    fn campos(&self, _tecla: &str) -> Vec<Campo> {
        vec![Campo {
            id: CAMPO.to_owned(),
            rotulo: frase("expressão", "expression").to_owned(),
            padrao: PADRAO.replace(';', &separador().to_string()),
            tipo: TipoCampo::Texto,
        }]
    }

    fn calcular(&self, entrada: &Entrada) -> Result<Saida, Erro> {
        let texto = entrada
            .campos
            .iter()
            .find(|(id, _)| id == CAMPO)
            .map_or("", |(_, texto)| texto.trim());
        let conta = resolver(texto, entrada.ans)?;

        let mut fatos = Vec::new();
        if let Some(fracao) = conta.fracao() {
            fatos.push((frase("Como fração", "As a fraction").to_owned(), fracao));
        }
        if let Some(porcentagem) = conta.porcentagem(ALGARISMOS_VISOR) {
            fatos.push((
                frase("Em porcentagem", "As a percentage").to_owned(),
                porcentagem,
            ));
        }
        let visor = conta.texto(ALGARISMOS_VISOR);
        Ok(Saida {
            // Texto colado pode trazer tabulação e quebra: a linha é uma só.
            linha: format!(
                "{} =",
                com_simbolos(&texto.split_whitespace().collect::<Vec<_>>().join(" "))
            ),
            resultado: Resultado::Numero {
                // Abaixo do menor f64 normal os algarismos somem, até virar 0 em
                // 10^−400. O visor mostra, mas Ans e MS não levam outro número.
                valor: (conta.valor.abs() >= f64::MIN_POSITIVE || visor == "0")
                    .then_some(conta.valor),
                texto: visor,
            },
            passos: encurtar(conta.passos),
            fatos,
            grafico: None,
        })
    }
}

/// Mantém o começo e a última conta, que é a que dá o resultado.
fn encurtar(mut passos: Vec<Passo>) -> Vec<Passo> {
    if passos.len() <= MAIS_PASSOS {
        return passos;
    }
    let ultimo = passos.split_off(passos.len() - 1);
    let omitidos = passos.split_off(MAIS_PASSOS - 2).len();
    passos.push(Passo {
        titulo: frase("Continue na mesma ordem", "Continue in the same order").to_owned(),
        conta: frase(
            format!("… mais {omitidos} contas, que não cabem aqui"),
            format!("… {omitidos} more operations, which do not fit here"),
        ),
    });
    passos.extend(ultimo);
    passos
}

#[cfg(test)]
mod testes {
    use super::*;

    fn calcular(texto: &str) -> Result<Saida, Erro> {
        Expressao.calcular(&Entrada {
            campos: vec![(CAMPO.to_owned(), texto.to_owned())],
            ..Entrada::default()
        })
    }

    #[test]
    fn pequeno_demais_para_f64_nao_vai_para_a_memoria() {
        for (texto, visor, esperado) in [
            ("10^−400", "1e−400", None),
            ("−10^−400", "−1e−400", None),
            ("3×10^−324", "3e−324", None),
            ("0,3^615", "2,688881435e−322", None),
            ("3×10^−308", "3e−308", Some(3e-308)),
            ("1−1", "0", Some(0.0)),
        ] {
            let saida = calcular(texto).unwrap();
            assert_eq!(
                saida.resultado,
                Resultado::Numero {
                    texto: visor.to_owned(),
                    valor: esperado
                }
            );
        }
    }

    #[test]
    fn exemplo_que_abre_o_modo() {
        let saida = calcular(PADRAO).unwrap();
        assert_eq!(saida.linha, "C(5;2)×C(4;1)÷C(9;3) =");
        assert!(matches!(
            &saida.resultado,
            Resultado::Numero { texto, valor: Some(_) } if texto == "0,4761904762"
        ));
        assert_eq!(
            saida.fatos,
            [
                ("Como fração".to_owned(), "10/21".to_owned()),
                ("Em porcentagem".to_owned(), "47,61904762%".to_owned()),
            ]
        );
        assert_eq!(saida.passos.len(), 5);
    }

    #[test]
    fn cauda_pequena_aparece() {
        let saida = calcular("Φ(-8)").unwrap();
        assert_eq!(saida.linha, "Φ(−8) =");
        assert!(matches!(
            &saida.resultado,
            Resultado::Numero { texto, .. } if texto == "6,220960574e−16"
        ));
        // Nenhuma fração a esta distância de zero.
        assert_eq!(saida.fatos.len(), 1);
    }

    /// O que se digita sem os símbolos dá a mesma conta, já com eles.
    #[test]
    fn nomes_por_extenso() {
        for (digitado, simbolos) in [
            ("sqrt(2)*pi", "√(2)×π"),
            ("2pi", "2π"),
            ("1-phi(8)", "1−Φ(8)"),
            ("P(5;2)/C(5;2)", "A(5;2)÷C(5;2)"),
            ("exp(pi)+phi(sqrt(4))", "exp(π)+Φ(√(4))"),
        ] {
            let saida = calcular(digitado).unwrap();
            assert_eq!(saida.linha, format!("{simbolos} ="));
            assert_eq!(saida, calcular(simbolos).unwrap());
        }
        for (texto, palavra) in [
            ("Phi(1)", "“Phi”"),
            ("2+Perm(5;2)", "“Perm”"),
            ("sqr(4)", "“sqr”"),
            ("seno(1)", "“seno”"),
        ] {
            let erro = calcular(texto).unwrap_err().0;
            assert!(erro.starts_with(palavra) && erro.contains("phi"), "{erro}");
        }
    }

    #[test]
    fn porcentagem_que_nao_cabe_some() {
        assert!(calcular("1,7×10^308").unwrap().fatos.is_empty());
    }

    #[test]
    fn passos_demais_sao_cortados_com_aviso() {
        assert_eq!(
            calcular(&format!("1{}", "+1".repeat(12)))
                .unwrap()
                .passos
                .len(),
            12
        );
        let passos = calcular(&format!("1{}", "+1".repeat(30))).unwrap().passos;
        assert_eq!(passos.len(), 12);
        assert_eq!(passos[9].conta, "10 + 1 = 11");
        assert!(passos[10].conta.contains("mais 19 contas"));
        assert_eq!(passos[11].conta, "30 + 1 = 31");
    }

    #[test]
    fn campo_ausente_ou_vazio() {
        assert_eq!(calcular(" ").unwrap_err().0, "Digite uma expressão");
        assert!(Expressao.calcular(&Entrada::default()).is_err());
    }

    /// Toda tecla escreve algo que o analisador entende.
    #[test]
    fn teclas_escrevem_o_que_se_le() {
        for tecla in Expressao.teclas() {
            let Acao::Insere(texto) = tecla.acao else {
                panic!("{} deveria inserir texto", tecla.id);
            };
            let conta = match tecla.id {
                "comb" | "arr" | "rep" => format!("{texto}5;2)"),
                "fatorial" => format!("3{texto}"),
                "abre" => format!("{texto}3)"),
                "fecha" => format!("(3{texto}"),
                "separador" => format!("C(5{texto}2)"),
                "pi" | "e" | "ans" => texto.to_owned(),
                _ if texto.ends_with('(') => format!("{texto}1)"),
                _ => format!("3{texto}2"),
            };
            assert!(resolver(&conta, Some(1.0)).is_ok(), "{conta}");
        }
    }
}
