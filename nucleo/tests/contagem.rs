//! Propriedades e bordas da contagem exata e do modo Contagem.
//!
//! O esperado vem de recorrências que só usam a soma e o produto por número
//! pequeno, conferidos à parte em `inteiro.rs`. As varreduras completas ficam
//! em vários `#[test]`, cada um com os n de mesmo resto, para rodar em paralelo.

#![allow(clippy::unwrap_used, clippy::panic)]

use nucleo::combinatoria::{
    arranjo, catalan, circular, combinacao, combinacao_repeticao, desarranjo, fatorial,
    fatorial_ate, permutacao_repeticao, potencia, stirling2,
};
use nucleo::expressao::resolver;
use nucleo::inteiro::Inteiro;
use nucleo::modo::{Entrada, Erro, Modo, Resultado, Saida};
use nucleo::modos::contagem::Contagem;

struct Sorteio(u64);

impl Sorteio {
    /// xorshift64 (Marsaglia, 2003), de 0 até `limite`.
    fn ate(&mut self, limite: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % (u64::from(limite) + 1)) as u32
    }
}

fn i(n: u32) -> Inteiro {
    Inteiro::novo(u64::from(n))
}

/// Uma varredura completa dividida em doze testes.
macro_rules! em_partes {
    ($nome:ident, $funcao:path) => {
        mod $nome {
            macro_rules! parte {
                ($p:ident, $r:expr) => {
                    #[test]
                    fn $p() {
                        $funcao($r, 12);
                    }
                };
            }
            parte!(p00, 0);
            parte!(p01, 1);
            parte!(p02, 2);
            parte!(p03, 3);
            parte!(p04, 4);
            parte!(p05, 5);
            parte!(p06, 6);
            parte!(p07, 7);
            parte!(p08, 8);
            parte!(p09, 9);
            parte!(p10, 10);
            parte!(p11, 11);
        }
    };
}

/// C(n;k) com k até n/2, contra o triângulo de Pascal (DLMF 26.3.5): todo k com
/// n até 400; daí até 1000, as bordas e um k em cada treze. A outra metade está
/// em [`simetria_da_combinacao`]. A varredura inteira levaria mais de um minuto
/// de processador sem otimização.
fn pascal(resto: u32, partes: u32) {
    let mut linha = vec![i(1)];
    for n in 0..=1000_u32 {
        if n % partes == resto {
            for (k, esperado) in (0..).zip(&linha) {
                if n <= 400 || k <= 2 || k + 1 >= n / 2 || (k + n) % 13 == 0 {
                    assert_eq!(&combinacao(n, k).unwrap(), esperado, "C({n};{k})");
                }
            }
        }
        // Só a metade esquerda; no meio da linha nova, o vizinho que falta é o simétrico.
        let mut nova = vec![i(1)];
        for k in 1..=n.div_ceil(2) as usize {
            let direita = linha.get(k).unwrap_or_else(|| &linha[n as usize - k]);
            nova.push(linha[k - 1].soma(direita));
        }
        linha = nova;
    }
}
em_partes!(triangulo_de_pascal, super::pascal);

/// S(n;k) contra a tabela por linhas (DLMF 26.8.22): todo k com n até 90; daí
/// até 200, um k em cada sete, as bordas e, na última linha, um em cada três.
/// A varredura inteira levaria mais de um minuto de processador sem otimização.
fn tabela_de_stirling(resto: u32, partes: u32) {
    let mut linha = vec![i(1)];
    for n in 0..=200_u32 {
        if n % partes == resto {
            for (k, esperado) in (0..).zip(&linha) {
                let borda = k <= 2 || k + 2 >= n;
                if n <= 90 || borda || (k + n) % 7 == 0 || (n == 200 && k % 3 == 0) {
                    assert_eq!(&stirling2(n, k).unwrap(), esperado, "S({n};{k})");
                }
            }
            for k in [n + 1, 201, 1000] {
                assert_eq!(stirling2(n, k).unwrap(), i(0), "S({n};{k})");
            }
        }
        let mut nova = vec![i(0)];
        for k in 1..=n + 1 {
            let anterior = &linha[k as usize - 1];
            nova.push(match linha.get(k as usize) {
                Some(acima) => acima.produto(&i(k)).soma(anterior),
                None => anterior.clone(),
            });
        }
        linha = nova;
    }
}
em_partes!(stirling_por_linhas, super::tabela_de_stirling);

/// A(n;k) = A(n;k−1)·(n−k+1): todo k com n até 300 e nos dois últimos n, e
/// k até 30 nos demais.
fn arranjos(resto: u32, partes: u32) {
    for n in (resto..=1000).step_by(partes as usize) {
        let ultimo = if n <= 300 || n >= 999 { n } else { 30 };
        let mut esperado = i(1);
        for k in 0..=ultimo {
            assert_eq!(arranjo(n, k).unwrap(), esperado, "A({n};{k})");
            esperado = esperado.produto(&i(n - k));
        }
    }
}
em_partes!(arranjo_por_recorrencia, super::arranjos);

#[test]
fn simetria_da_combinacao() {
    for n in (0..=1000).step_by(7).chain([1, 2, 999, 1000]) {
        for k in (0..=n).step_by(23).chain([0, n / 2, n]) {
            assert_eq!(
                combinacao(n, k).unwrap(),
                combinacao(n, n - k).unwrap(),
                "C({n};{k})"
            );
        }
    }
}

#[test]
fn arranjo_e_combinacao_vezes_fatorial() {
    let mut s = Sorteio(0x2545_F491_4F6C_DD1D);
    for _ in 0..1500 {
        let n = s.ate(1000);
        let k = s.ate(n);
        assert_eq!(
            arranjo(n, k).unwrap(),
            combinacao(n, k).unwrap().produto(&fatorial(k).unwrap()),
            "A({n};{k})"
        );
    }
}

/// n! = (n · … · m) · (m − 1)!
#[test]
fn fatorial_ate_completa_o_fatorial() {
    let mut s = Sorteio(0x9E37_79B9_7F4A_7C15);
    for _ in 0..500 {
        let n = 1 + s.ate(999);
        let m = 1 + s.ate(n - 1);
        assert_eq!(
            fatorial_ate(n, m)
                .unwrap()
                .produto(&fatorial(m - 1).unwrap()),
            fatorial(n).unwrap(),
            "{n} até {m}"
        );
        assert!(fatorial_ate(n, n + 1).is_err());
    }
    assert!(fatorial_ate(5, 0).is_err());
    assert!(fatorial_ate(1001, 1000).is_err());
}

#[test]
fn k_maior_que_n_da_zero() {
    for n in (0..1000).step_by(37).chain([999]) {
        for k in [n + 1, 1000] {
            assert_eq!(combinacao(n, k).unwrap(), i(0), "C({n};{k})");
            assert_eq!(arranjo(n, k).unwrap(), i(0), "A({n};{k})");
        }
    }
}

#[test]
fn fatorial_e_circular_por_recorrencia() {
    let mut esperado = i(1);
    for n in 0..=1000 {
        assert_eq!(fatorial(n).unwrap(), esperado, "{n}!");
        if n < 1000 {
            assert_eq!(circular(n + 1).unwrap(), esperado, "circ({})", n + 1);
        }
        esperado = esperado.produto(&i(n + 1));
    }
}

/// CR(n;k) = CR(n−1;k) + CR(n;k−1), com a borda CR(n;0) = 1 e CR(0;k) = 0.
#[test]
fn combinacao_com_repeticao_por_recorrencia() {
    let mut linha = vec![i(0); 121];
    linha[0] = i(1);
    for n in 0..=120 {
        if n > 0 {
            for k in 1..linha.len() {
                linha[k] = linha[k].soma(&linha[k - 1]);
            }
        }
        for (k, esperado) in (0..).zip(&linha) {
            assert_eq!(
                &combinacao_repeticao(n, k).unwrap(),
                esperado,
                "CR({n};{k})"
            );
        }
    }
}

#[test]
fn combinacao_com_repeticao_ate_o_limite() {
    let mut s = Sorteio(0x9E37_79B9_7F4A_7C15);
    let mut pares = vec![(1000, 1000), (1000, 1), (1, 1000), (999, 1000), (2, 1000)];
    pares.extend((0..400).map(|_| (s.ate(998) + 2, s.ate(999) + 1)));
    for (n, k) in pares {
        let vizinhos = combinacao_repeticao(n - 1, k)
            .unwrap()
            .soma(&combinacao_repeticao(n, k - 1).unwrap());
        assert_eq!(combinacao_repeticao(n, k).unwrap(), vizinhos, "CR({n};{k})");
        if n + k <= 1001 {
            assert_eq!(combinacao(n + k - 1, k).unwrap(), vizinhos, "CR({n};{k})");
        }
    }
}

#[test]
fn potencia_por_recorrencia() {
    for n in (0..=40).chain([99, 100, 500, 999, 1000]) {
        let mut esperado = i(1);
        for k in 0..=1000 {
            if k <= 60 || k % 97 == 0 || k >= 999 {
                assert_eq!(potencia(n, k).unwrap(), esperado, "{n}^{k}");
            }
            esperado = esperado.produto(&i(n));
        }
    }
}

/// (a+b+c)! = PR(a;b;c)·a!·b!·c!, e a ordem dos três não importa.
#[test]
fn permutacao_com_repeticao() {
    let mut s = Sorteio(0xD1B5_4A32_D192_ED03);
    let mut trios = vec![
        (0, 0, 0),
        (1000, 0, 0),
        (0, 0, 1000),
        (334, 333, 333),
        (1, 998, 1),
    ];
    for _ in 0..500 {
        let a = s.ate(1000);
        let b = s.ate(1000 - a);
        trios.push((a, b, s.ate(1000 - a - b)));
    }
    for (a, b, c) in trios {
        let valor = permutacao_repeticao(a, b, c).unwrap();
        let volta = valor
            .produto(&fatorial(a).unwrap())
            .produto(&fatorial(b).unwrap())
            .produto(&fatorial(c).unwrap());
        assert_eq!(volta, fatorial(a + b + c).unwrap(), "PR({a};{b};{c})");
        assert_eq!(permutacao_repeticao(c, a, b).unwrap(), valor);
    }
}

/// D(n) = n·D(n−1) + (−1)ⁿ, diferente da recorrência que o núcleo usa.
fn desarranjos(parte: u32, partes: u32) {
    let (de, ate) = (1000 * parte / partes, 1000 * (parte + 1) / partes);
    let mut anterior = desarranjo(de).unwrap();
    assert!(de > 0 || anterior == i(1));
    for n in de + 1..=ate {
        let atual = desarranjo(n).unwrap();
        let vezes = anterior.produto(&i(n));
        if n % 2 == 0 {
            assert_eq!(atual, vezes.soma(&i(1)), "D({n})");
        } else {
            assert_eq!(atual.soma(&i(1)), vezes, "D({n})");
        }
        anterior = atual;
    }
}
em_partes!(desarranjo_pela_outra_recorrencia, super::desarranjos);

/// n! = Σ C(n;k)·D(k): toda permutação fixa n−k itens e desarranja o resto.
#[test]
fn desarranjos_somam_o_fatorial() {
    for n in (0..=60).chain([200]) {
        let soma = (0..=n).fold(i(0), |s, k| {
            s.soma(&combinacao(n, k).unwrap().produto(&desarranjo(k).unwrap()))
        });
        assert_eq!(soma, fatorial(n).unwrap(), "n = {n}");
    }
}

/// (n+2)·Cat(n+1) = (4n+2)·Cat(n), DLMF 26.5.4.
fn catalans(parte: u32, partes: u32) {
    let (de, ate) = (1000 * parte / partes, 1000 * (parte + 1) / partes);
    let mut anterior = catalan(de).unwrap();
    assert!(de > 0 || anterior == i(1));
    for n in de..ate {
        let proximo = catalan(n + 1).unwrap();
        assert_eq!(
            proximo.produto(&i(n + 2)),
            anterior.produto(&i(4 * n + 2)),
            "Cat({})",
            n + 1
        );
        anterior = proximo;
    }
}
em_partes!(catalan_por_recorrencia, super::catalans);

/// Cat(n+1) = Σ Cat(k)·Cat(n−k), DLMF 26.5.3.
#[test]
fn catalan_por_convolucao() {
    let todos: Vec<Inteiro> = (0..=100).map(|n| catalan(n).unwrap()).collect();
    for n in 0..100 {
        let soma = (0..=n).fold(i(0), |s, k| s.soma(&todos[k].produto(&todos[n - k])));
        assert_eq!(soma, todos[n + 1]);
    }
}

/// Σ S(n;k)·A(x;k) = xⁿ, DLMF 26.8.10.
#[test]
fn stirling_reconstroi_a_potencia() {
    for n in (0..=30).chain([100, 200]) {
        let coluna: Vec<Inteiro> = (0..=n).map(|k| stirling2(n, k).unwrap()).collect();
        for x in [0, 1, 2, 3, 7, 10, 50, 201, 1000] {
            let soma = (0..).zip(&coluna).fold(i(0), |s, (k, valor)| {
                s.soma(&valor.produto(&arranjo(x, k).unwrap()))
            });
            assert_eq!(soma, potencia(x, n).unwrap(), "x = {x}, n = {n}");
        }
    }
}

#[test]
fn acima_do_limite_e_erro() {
    for grande in [1001, 1002, 4_294_967, u32::MAX - 1, u32::MAX] {
        for f in [fatorial, circular, desarranjo, catalan] {
            assert!(f(grande).is_err(), "{grande}");
        }
        for f in [
            arranjo,
            combinacao,
            combinacao_repeticao,
            potencia,
            stirling2,
        ] {
            for outro in [0, 1, 200, 1000, grande] {
                assert!(f(grande, outro).is_err(), "{grande} {outro}");
                assert!(f(outro, grande).is_err(), "{outro} {grande}");
            }
        }
        assert!(permutacao_repeticao(grande, grande, grande).is_err());
        assert!(permutacao_repeticao(0, 0, grande).is_err());
    }
    assert!(stirling2(200, 1000).is_ok());
    assert!(stirling2(201, 0).is_err());
    assert!(circular(0).is_err());
    assert!(permutacao_repeticao(500, 500, 1).is_err());
}

// ------------------------------------------------------------------ o modo

fn calcular(tecla: &str, valores: &[&str]) -> Result<Saida, Erro> {
    Contagem.calcular(&Entrada {
        tecla: tecla.to_owned(),
        campos: Contagem
            .campos(tecla)
            .into_iter()
            .zip(valores)
            .map(|(campo, valor)| (campo.id, (*valor).to_owned()))
            .collect(),
        ..Entrada::default()
    })
}

/// Como o número exato deveria aparecer no visor, refeito a partir dos dígitos:
/// até 10 dígitos com ponto de milhar; acima, 7 algarismos sem zeros à direita.
fn visor_esperado(digitos: &str) -> String {
    if digitos.len() <= 10 {
        let mut saida = String::new();
        for (posicao, c) in digitos.chars().enumerate() {
            if posicao > 0 && (digitos.len() - posicao).is_multiple_of(3) {
                saida.push('.');
            }
            saida.push(c);
        }
        return saida;
    }
    let mut expoente = digitos.len() - 1;
    let mut mantissa: u32 = digitos[..7].parse().unwrap();
    mantissa += u32::from(&digitos[7..8] >= "5");
    if mantissa == 10_000_000 {
        mantissa = 1_000_000;
        expoente += 1;
    }
    let texto = mantissa.to_string();
    let decimais = texto[1..].trim_end_matches('0');
    let virgula = if decimais.is_empty() { "" } else { "," };
    format!("{}{virgula}{decimais}e{expoente}", &texto[..1])
}

/// Visor, valor e último passo dizem o mesmo número que a função exata.
#[test]
fn a_tela_mostra_o_numero_exato() {
    let mut s = Sorteio(0x94D0_49BB_1331_11EB);
    for tecla in [
        "fat", "ate", "arr", "comb", "rep", "pot", "circ", "pr", "des", "sti", "cat",
    ] {
        for rodada in 0..120 {
            let maximo = [6, 30, 200, 333][rodada % 4];
            let args: Vec<u32> = Contagem
                .campos(tecla)
                .iter()
                .map(|_| s.ate(maximo))
                .collect();
            let Some(exato) = nucleo::referencia::exato(tecla, &args) else {
                panic!("{tecla} não existe na referência");
            };
            let textos: Vec<String> = args.iter().map(u32::to_string).collect();
            let textos: Vec<&str> = textos.iter().map(String::as_str).collect();
            let saida = calcular(tecla, &textos);
            let Ok(exato) = exato else {
                assert!(saida.is_err(), "{tecla} {args:?}");
                continue;
            };
            let saida = saida.unwrap();
            let Resultado::Numero { texto, valor } = &saida.resultado else {
                panic!("{tecla} {args:?}: {:?}", saida.resultado);
            };
            assert_eq!(texto, &visor_esperado(&exato), "{tecla} {args:?}");
            let esperado = exato.parse::<f64>().unwrap();
            assert_eq!(*valor, esperado.is_finite().then_some(esperado));
            let ultimo = &saida.passos.last().unwrap().conta;
            if exato.len() <= 320 {
                assert_eq!(ultimo.replace('.', ""), exato, "{tecla} {args:?}");
            } else {
                assert_eq!(ultimo, &format!("Número com {} dígitos", exato.len()));
            }
        }
    }
}

/// Com até 6 fatores o passo mostra a conta toda: refeita, dá o resultado.
#[test]
fn passo_dos_fatores_refeito() {
    for tecla in ["arr", "comb", "rep"] {
        for n in [1, 2, 5, 6, 7, 60, 999, 1000] {
            for k in 0..=6_u32.min(n) {
                let saida = calcular(tecla, &[&n.to_string(), &k.to_string()]).unwrap();
                let conta = &saida.passos[1].conta;
                let refeito = resolver(&conta.replace('·', "×"), None).unwrap().valor;
                let exato = nucleo::referencia::exato(tecla, &[n, k]).unwrap().unwrap();
                let esperado: f64 = exato.parse().unwrap();
                assert!(
                    (refeito - esperado).abs() <= 1e-13 * esperado,
                    "{tecla}({n};{k}): {conta} = {refeito}, esperado {exato}"
                );
            }
        }
    }
}

/// O passo escreve C(n + k − 1; k) com os números: a conta de n + k − 1 tem de
/// estar certa.
#[test]
fn passo_da_combinacao_com_repeticao() {
    for (n, k) in [(5, 2), (1, 0), (1, 1), (1000, 1000), (0, 1), (0, 5), (0, 0)] {
        let saida = calcular("rep", &[&n.to_string(), &k.to_string()]).unwrap();
        for passo in &saida.passos {
            if let Some(mostrado) = passo.conta.strip_prefix("C(n + k − 1; k) = ") {
                let certo = format!("C({}; {k})", n + k - 1);
                assert_eq!(mostrado, certo, "passo de CR({n};{k})");
            }
        }
    }
}

/// Quem segue a faixa dita na mensagem não pode receber outro erro.
#[test]
fn a_faixa_da_mensagem_vale_para_a_tecla() {
    let mut falhas = Vec::new();
    for tecla in [
        "fat", "circ", "des", "cat", "arr", "comb", "rep", "pot", "sti",
    ] {
        for errado in ["−1", "2,5", "1001"] {
            let campos = Contagem.campos(tecla).len();
            let mensagem = calcular(tecla, &[errado, "2"][..campos]).unwrap_err().0;
            let numeros: Vec<&str> = mensagem
                .split(|c: char| !c.is_ascii_digit())
                .filter(|t| !t.is_empty())
                .collect();
            for limite in numeros {
                if let Err(e) = calcular(tecla, &[limite, "2"][..campos]) {
                    falhas.push(format!(
                        "{tecla}, n = {errado}: “{mensagem}”; com n = {limite}: “{e}”"
                    ));
                }
            }
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

/// Um decimal não é inteiro, mesmo quando o f64 mais próximo é.
#[test]
fn decimal_que_arredonda_para_inteiro_e_recusado() {
    let mut falhas = Vec::new();
    for texto in [
        "2,5",
        "4,99999999999999999999",
        "1000,00000000000000001",
        "1e−400",
    ] {
        if let Ok(saida) = calcular("fat", &[texto]) {
            falhas.push(format!("n = {texto} virou {}", saida.linha));
        }
    }
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}
