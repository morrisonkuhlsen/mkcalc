//! Contagem exata, com n e k de 0 a 1000.
//!
//! Toda conta fica em [`Inteiro`]; nenhuma passa por `f64`.

use crate::idioma::frase;
use crate::inteiro::Inteiro;
use crate::modo::Erro;

const MAXIMO: u32 = 1000;
const MAXIMO_STIRLING: u32 = 200;

fn conferir(nome: &str, valor: u32, maximo: u32) -> Result<(), Erro> {
    if valor <= maximo {
        return Ok(());
    }
    Err(Erro(frase(
        format!("{nome} precisa estar entre 0 e {maximo}"),
        format!("{nome} must be between 0 and {maximo}"),
    )))
}

/// Produto de todos os inteiros de `de` até `ate`; 1 se a faixa é vazia.
fn produto_da_faixa(de: u32, ate: u32) -> Inteiro {
    // Junta fatores enquanto o grupo cabe em 10⁹ (uma parte do Inteiro): cada
    // volta sobre o número grande passa a valer por três ou mais fatores.
    let mut resultado = Inteiro::novo(1);
    let mut grupo = 1_u64;
    for i in (de..=ate).map(u64::from) {
        if grupo * i >= 1_000_000_000 {
            resultado = resultado.produto(&Inteiro::novo(grupo));
            grupo = 1;
        }
        grupo *= i;
    }
    resultado.produto(&Inteiro::novo(grupo))
}

fn dividir(a: &Inteiro, b: &Inteiro) -> Result<Inteiro, Erro> {
    // Só falha se houver defeito nas contas; melhor um erro que um número errado.
    a.dividir_exato(b).ok_or_else(|| {
        Erro(
            frase(
                "Não foi possível concluir esta contagem",
                "This count could not be completed",
            )
            .to_owned(),
        )
    })
}

/// C(n;k) = n·(n−1)⋯(n−k+1) ÷ k!, sem o limite de 1000: a combinação com
/// repetição e Catalan precisam de n até 2000.
fn binomial(n: u32, k: u32) -> Result<Inteiro, Erro> {
    if k > n {
        return Ok(Inteiro::novo(0));
    }
    let k = k.min(n - k);
    dividir(&produto_da_faixa(n - k + 1, n), &produto_da_faixa(1, k))
}

/// n!
///
/// # Errors
/// n acima de 1000.
pub fn fatorial(n: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    Ok(produto_da_faixa(1, n))
}

/// A(n;k): listas ordenadas de k itens distintos entre n.
///
/// # Errors
/// n ou k acima de 1000.
pub fn arranjo(n: u32, k: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    conferir("k", k, MAXIMO)?;
    if k > n {
        return Ok(Inteiro::novo(0));
    }
    Ok(produto_da_faixa(n - k + 1, n))
}

/// n · (n − 1) · … · `ultimo`: o fatorial que para antes do 1.
///
/// # Errors
/// n acima do limite, ou `ultimo` fora de 1 a n.
pub fn fatorial_ate(n: u32, ultimo: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    if ultimo == 0 || ultimo > n {
        return Err(Erro(
            frase(
                "O último fator precisa estar entre 1 e n",
                "The last factor must be between 1 and n",
            )
            .to_owned(),
        ));
    }
    Ok(produto_da_faixa(ultimo, n))
}

/// C(n;k): grupos de k itens distintos entre n.
///
/// # Errors
/// n ou k acima de 1000.
pub fn combinacao(n: u32, k: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    conferir("k", k, MAXIMO)?;
    binomial(n, k)
}

/// CR(n;k) = C(n+k−1;k): grupos de k itens entre n tipos, podendo repetir.
///
/// # Errors
/// n ou k acima de 1000.
pub fn combinacao_repeticao(n: u32, k: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    conferir("k", k, MAXIMO)?;
    if k == 0 {
        // À parte porque n + k − 1 seria negativo em CR(0;0).
        return Ok(Inteiro::novo(1));
    }
    binomial(n + k - 1, k)
}

/// nᵏ, com 0⁰ = 1.
///
/// # Errors
/// n ou k acima de 1000.
pub fn potencia(n: u32, k: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    conferir("k", k, MAXIMO)?;
    Ok(Inteiro::novo(u64::from(n)).potencia(k))
}

/// Permutação circular, (n−1)!.
///
/// # Errors
/// n igual a zero ou acima de 1000.
pub fn circular(n: u32) -> Result<Inteiro, Erro> {
    if n == 0 || n > MAXIMO {
        return Err(Erro(frase(
            format!("n precisa estar entre 1 e {MAXIMO}"),
            format!("n must be between 1 and {MAXIMO}"),
        )));
    }
    Ok(produto_da_faixa(1, n - 1))
}

/// (a+b+c)! ÷ (a!·b!·c!)
///
/// # Errors
/// Soma a + b + c acima de 1000.
pub fn permutacao_repeticao(a: u32, b: u32, c: u32) -> Result<Inteiro, Erro> {
    // Soma em u64: três u32 grandes estourariam u32.
    if u64::from(a) + u64::from(b) + u64::from(c) > u64::from(MAXIMO) {
        return Err(Erro(frase(
            format!("A soma a + b + c não pode passar de {MAXIMO}"),
            format!("The sum a + b + c cannot exceed {MAXIMO}"),
        )));
    }
    // Escolhe os lugares de a no total e, no que sobra, os de b.
    Ok(binomial(a + b + c, a)?.produto(&binomial(b + c, b)?))
}

/// Desarranjos: permutações de n itens em que nenhum fica no próprio lugar.
///
/// # Errors
/// n acima de 1000.
pub fn desarranjo(n: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    // D(i) = (i−1)·(D(i−1) + D(i−2)): o item 1 vai para um de i−1 lugares, e o
    // dono desse lugar ou troca com ele ou não. Só soma, sem precisar de sinal.
    let (mut anterior, mut atual) = (Inteiro::novo(1), Inteiro::novo(0));
    if n == 0 {
        return Ok(anterior);
    }
    for i in 2..=n {
        let proximo = anterior
            .soma(&atual)
            .produto(&Inteiro::novo(u64::from(i - 1)));
        anterior = atual;
        atual = proximo;
    }
    Ok(atual)
}

/// Stirling de 2ª espécie: partições de n itens em k grupos não vazios.
///
/// # Errors
/// n acima de 200 ou k acima de 1000.
pub fn stirling2(n: u32, k: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO_STIRLING)?;
    conferir("k", k, MAXIMO)?;
    if k > n {
        return Ok(Inteiro::novo(0));
    }
    if k == 0 {
        return Ok(Inteiro::novo(u64::from(n == 0)));
    }
    // S(m;j) = j·S(m−1;j) + S(m−1;j−1), DLMF 26.8.22. Percorre as diagonais
    // d = m − j: a diagonal 0 é toda 1, e cada uma sai da anterior por
    // S(j+d;j) = j·S(j+d−1;j) + S(j−1+d;j−1). Assim só há k·(n−k) contas.
    let mut diagonal = vec![Inteiro::novo(1); k as usize];
    for _ in 0..n - k {
        let mut vizinho = Inteiro::novo(0);
        for (j, valor) in (1_u64..).zip(&mut diagonal) {
            *valor = valor.produto(&Inteiro::novo(j)).soma(&vizinho);
            vizinho.clone_from(valor);
        }
    }
    Ok(diagonal.pop().unwrap_or_else(|| Inteiro::novo(0)))
}

/// Número de Catalan, C(2n;n) ÷ (n+1).
///
/// # Errors
/// n acima de 1000.
pub fn catalan(n: u32) -> Result<Inteiro, Erro> {
    conferir("n", n, MAXIMO)?;
    dividir(&binomial(2 * n, n)?, &Inteiro::novo(u64::from(n) + 1))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn t(r: Result<Inteiro, Erro>) -> String {
        r.unwrap().to_string()
    }

    #[test]
    fn casos_combinados() {
        assert_eq!(t(fatorial(0)), "1");
        assert_eq!(t(potencia(0, 0)), "1");
        assert_eq!(t(potencia(0, 3)), "0");
        assert_eq!(t(combinacao_repeticao(0, 0)), "1");
        assert_eq!(t(combinacao_repeticao(0, 1)), "0");
        assert_eq!(t(combinacao_repeticao(0, 1000)), "0");
        assert_eq!(t(circular(1)), "1");
        assert_eq!(t(stirling2(0, 0)), "1");
        assert_eq!(t(stirling2(5, 0)), "0");
        assert_eq!(t(permutacao_repeticao(0, 0, 0)), "1");
        for f in [arranjo, combinacao, stirling2] {
            assert_eq!(t(f(3, 5)), "0");
            assert_eq!(t(f(0, 1000)), "0");
        }
    }

    #[test]
    fn fora_do_limite_diz_o_que_corrigir() {
        let e = |r: Result<Inteiro, Erro>| r.unwrap_err().0;
        for f in [fatorial, desarranjo, catalan] {
            assert!(f(1000).is_ok());
            assert_eq!(e(f(1001)), "n precisa estar entre 0 e 1000");
            assert!(f(u32::MAX).is_err());
        }
        for f in [arranjo, combinacao, combinacao_repeticao, potencia] {
            assert!(f(1000, 1000).is_ok());
            assert_eq!(e(f(1001, 2)), "n precisa estar entre 0 e 1000");
            assert_eq!(e(f(2, 1001)), "k precisa estar entre 0 e 1000");
            assert!(f(u32::MAX, u32::MAX).is_err());
        }
        assert!(circular(1000).is_ok());
        assert_eq!(e(circular(0)), "n precisa estar entre 1 e 1000");
        assert!(circular(1001).is_err());
        assert!(stirling2(200, 200).is_ok());
        assert_eq!(e(stirling2(201, 2)), "n precisa estar entre 0 e 200");
        assert_eq!(e(stirling2(2, 1001)), "k precisa estar entre 0 e 1000");
        assert!(permutacao_repeticao(1000, 0, 0).is_ok());
        assert_eq!(
            e(permutacao_repeticao(500, 500, 1)),
            "A soma a + b + c não pode passar de 1000"
        );
        assert!(permutacao_repeticao(u32::MAX, u32::MAX, u32::MAX).is_err());
    }

    /// Identidades que ligam funções calculadas por caminhos diferentes.
    #[test]
    fn identidades() {
        // Pascal e simetria, com a linha até o maior n.
        for n in [1, 2, 37, 500, 1000] {
            for k in (1..=n).step_by(1 + n as usize / 40) {
                let soma = combinacao(n - 1, k - 1)
                    .unwrap()
                    .soma(&combinacao(n - 1, k).unwrap());
                assert_eq!(combinacao(n, k).unwrap(), soma, "C({n};{k})");
                assert_eq!(combinacao(n, k), combinacao(n, n - k));
            }
        }
        // Σ C(n;k)·D(k) = n!
        for n in [0, 1, 2, 9, 60] {
            let soma = (0..=n).fold(Inteiro::novo(0), |s, k| {
                s.soma(&combinacao(n, k).unwrap().produto(&desarranjo(k).unwrap()))
            });
            assert_eq!(soma, fatorial(n).unwrap(), "n = {n}");
        }
        // Σ S(n;k)·A(x;k) = xⁿ, DLMF 26.8.10.
        for (n, x) in [(0, 0), (1, 5), (10, 3), (40, 60), (200, 200)] {
            let soma = (0..=n).fold(Inteiro::novo(0), |s, k| {
                s.soma(&stirling2(n, k).unwrap().produto(&arranjo(x, k).unwrap()))
            });
            assert_eq!(soma, potencia(x, n).unwrap(), "{x}^{n}");
        }
    }
}
