//! Inteiro sem sinal de tamanho livre.
//!
//! A base é 10⁹ e não uma potência de 2: o visor precisa dos dígitos decimais,
//! e assim eles saem sem nenhuma conversão. Na contagem até 1000 o número tem
//! no máximo uns 3000 dígitos, onde a multiplicação escolar já sobra.

use std::cmp::Ordering;
use std::fmt;

const BASE: u64 = 1_000_000_000;
const DIGITOS_POR_PARTE: usize = 9;

/// Partes na base 10⁹, da menos para a mais significativa, sem zeros no topo.
/// O zero é a lista vazia; com isso cada valor tem uma única representação.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Inteiro {
    partes: Vec<u32>,
}

impl Inteiro {
    #[must_use]
    pub fn novo(valor: u64) -> Self {
        let mut partes = Vec::new();
        let mut resto = valor;
        while resto > 0 {
            partes.push((resto % BASE) as u32);
            resto /= BASE;
        }
        Self { partes }
    }

    fn de_partes(mut partes: Vec<u32>) -> Self {
        while partes.last() == Some(&0) {
            partes.pop();
        }
        Self { partes }
    }

    #[must_use]
    pub fn soma(&self, outro: &Self) -> Self {
        let (longo, curto) = if self.partes.len() >= outro.partes.len() {
            (&self.partes, &outro.partes)
        } else {
            (&outro.partes, &self.partes)
        };
        let mut partes = Vec::with_capacity(longo.len() + 1);
        let mut vai = 0;
        for (i, &a) in longo.iter().enumerate() {
            let t = u64::from(a) + u64::from(curto.get(i).copied().unwrap_or(0)) + vai;
            partes.push((t % BASE) as u32);
            vai = t / BASE;
        }
        partes.push(vai as u32);
        Self::de_partes(partes)
    }

    #[must_use]
    pub fn produto(&self, outro: &Self) -> Self {
        let mut partes = vec![0_u32; self.partes.len() + outro.partes.len()];
        for (i, &a) in self.partes.iter().enumerate() {
            let mut vai = 0;
            // t < 10⁹ + (10⁹ − 1)² + 10⁹, longe do limite de u64.
            for (destino, &b) in partes[i..].iter_mut().zip(&outro.partes) {
                let t = u64::from(*destino) + u64::from(a) * u64::from(b) + vai;
                *destino = (t % BASE) as u32;
                vai = t / BASE;
            }
            partes[i + outro.partes.len()] = vai as u32;
        }
        Self::de_partes(partes)
    }

    /// Potência por quadrados sucessivos. `0⁰ = 1`.
    #[must_use]
    pub fn potencia(&self, expoente: u32) -> Self {
        let mut resultado = Self::novo(1);
        for i in (0..u32::BITS - expoente.leading_zeros()).rev() {
            resultado = resultado.produto(&resultado);
            if expoente >> i & 1 == 1 {
                resultado = resultado.produto(self);
            }
        }
        resultado
    }

    /// Quociente quando a divisão é exata; `None` se sobra resto ou o divisor é zero.
    #[must_use]
    pub fn dividir_exato(&self, divisor: &Self) -> Option<Self> {
        let (quociente, resto) = self.dividir(divisor)?;
        resto.e_zero().then_some(quociente)
    }

    /// Quociente e resto; `None` com divisor zero.
    ///
    /// Knuth, *The Art of Computer Programming*, vol. 2, seção 4.3.1, algoritmo D.
    #[must_use]
    pub fn dividir(&self, divisor: &Self) -> Option<(Self, Self)> {
        let topo = u64::from(*divisor.partes.last()?);
        let n = divisor.partes.len();
        if self.partes.len() < n {
            return Some((Self::novo(0), self.clone()));
        }
        if n == 1 {
            let mut quociente = vec![0; self.partes.len()];
            let mut resto = 0;
            for (q, &a) in quociente.iter_mut().zip(&self.partes).rev() {
                let t = resto * BASE + u64::from(a);
                *q = (t / topo) as u32;
                resto = t % topo;
            }
            return Some((Self::de_partes(quociente), Self::novo(resto)));
        }

        // D1: com o topo do divisor ≥ BASE/2, a estimativa de cada dígito erra
        // no máximo por 2.
        let normal = BASE / (topo + 1);
        let fator = Self::novo(normal);
        let v = divisor.produto(&fator).partes;
        let mut u = self.produto(&fator).partes;
        u.resize(self.partes.len() + 1, 0);
        let (v1, v2) = (u64::from(v[n - 1]), u64::from(v[n - 2]));

        let mut quociente = vec![0; u.len() - n];
        for j in (0..quociente.len()).rev() {
            // D3: estima o dígito pelas duas partes do topo e corrige com a terceira.
            let t = u64::from(u[j + n]) * BASE + u64::from(u[j + n - 1]);
            let (mut q, mut r) = (t / v1, t % v1);
            while q >= BASE || q * v2 > r * BASE + u64::from(u[j + n - 2]) {
                q -= 1;
                r += v1;
                if r >= BASE {
                    break;
                }
            }
            // D4: subtrai q·v de u.
            if subtrair_multiplo(&mut u[j..=j + n], &v, q) {
                // D6: a estimativa ainda passou por 1; devolve um divisor.
                q -= 1;
                somar_de_volta(&mut u[j..=j + n], &v);
            }
            quociente[j] = q as u32;
        }
        // D8: desfaz a normalização, que o resto ainda carrega.
        let mut sobra = 0;
        for a in u.iter_mut().rev() {
            let t = sobra * BASE + u64::from(*a);
            *a = (t / normal) as u32;
            sobra = t % normal;
        }
        Some((Self::de_partes(quociente), Self::de_partes(u)))
    }

    #[must_use]
    pub fn e_zero(&self) -> bool {
        self.partes.is_empty()
    }

    #[must_use]
    pub fn e_um(&self) -> bool {
        self.partes == [1]
    }

    #[must_use]
    pub fn e_par(&self) -> bool {
        // A base é par: só a parte de baixo decide.
        self.partes.first().is_none_or(|p| p % 2 == 0)
    }

    /// O valor, se couber em `u64`.
    #[must_use]
    pub fn para_u64(&self) -> Option<u64> {
        self.partes.iter().rev().try_fold(0_u64, |t, &p| {
            t.checked_mul(BASE)?.checked_add(u64::from(p))
        })
    }

    /// O valor, se couber em `u128`.
    fn para_u128(&self) -> Option<u128> {
        self.partes.iter().rev().try_fold(0_u128, |t, &p| {
            t.checked_mul(u128::from(BASE))?.checked_add(u128::from(p))
        })
    }

    /// 10ᵏ, montado direto na base.
    #[must_use]
    pub fn dez_elevado_a(expoente: usize) -> Self {
        let mut partes = vec![0; expoente / DIGITOS_POR_PARTE];
        partes.push(10_u32.pow((expoente % DIGITOS_POR_PARTE) as u32));
        Self { partes }
    }

    /// Lê uma sequência de dígitos; o que não é dígito não pode estar nela.
    pub(crate) fn de_digitos(digitos: &str) -> Self {
        let partes = digitos
            .as_bytes()
            .rchunks(DIGITOS_POR_PARTE)
            .map(|grupo| {
                grupo
                    .iter()
                    .fold(0, |t, d| t * 10 + u32::from(d.wrapping_sub(b'0')))
            })
            .collect();
        Self::de_partes(partes)
    }

    /// Logaritmo decimal aproximado, para estimar tamanhos. O zero dá −∞.
    #[must_use]
    pub fn log10(&self) -> f64 {
        let topo = self
            .partes
            .iter()
            .rev()
            .take(3)
            .fold(0.0, |t, &p| t * BASE as f64 + f64::from(p));
        let abaixo = self.partes.len().saturating_sub(3) * DIGITOS_POR_PARTE;
        topo.log10() + abaixo as f64
    }

    /// `self − outro`, ou `None` se ficaria negativo.
    #[must_use]
    pub fn subtrair(&self, outro: &Self) -> Option<Self> {
        if self < outro {
            return None;
        }
        let mut partes = self.partes.clone();
        subtrair_multiplo(&mut partes, &outro.partes, 1);
        Some(Self::de_partes(partes))
    }

    /// Raiz quadrada, se for exata.
    #[must_use]
    pub fn raiz_exata(&self) -> Option<Self> {
        // 64 e 25 dividem a base, então a parte de baixo dá o resto. Quadrados
        // só deixam alguns restos: isto dispensa 9 em cada 10 não quadrados.
        let baixo = self.partes.first().copied().unwrap_or(0);
        let quadrado_mod = |m: u32| (0..m).any(|i| i * i % m == baixo % m);
        if !quadrado_mod(64) || !quadrado_mod(25) {
            return None;
        }
        if self.e_zero() {
            return Some(self.clone());
        }
        // Newton por cima: a sequência desce até o piso da raiz.
        let mut x = Self::dez_elevado_a(self.digitos().div_ceil(2));
        loop {
            let (quociente, _) = self.dividir(&x)?;
            let (y, _) = x.soma(&quociente).dividir(&Self::novo(2))?;
            if y >= x {
                return (x.produto(&x) == *self).then_some(x);
            }
            x = y;
        }
    }

    /// Máximo divisor comum. `mdc(0, b) = b`.
    ///
    /// Algoritmo de Lehmer: Knuth, vol. 2, seção 4.5.2, algoritmo L. As duas
    /// partes do topo (até 18 dígitos) decidem vários passos de Euclides de uma
    /// vez, e só então os números longos são atualizados.
    #[must_use]
    pub fn mdc(&self, outro: &Self) -> Self {
        let (mut a, mut b) = if self >= outro {
            (self.clone(), outro.clone())
        } else {
            (outro.clone(), self.clone())
        };
        while b.partes.len() > 2 {
            let n = a.partes.len();
            let topo = |x: &Self| {
                let p = |i: usize| i64::from(x.partes.get(i).copied().unwrap_or(0));
                p(n - 1) * BASE as i64 + p(n - 2)
            };
            match passos_de_euclides(topo(&a), topo(&b)) {
                Some([p, q, r, s]) => (a, b) = (a.combinar(p, &b, q), a.combinar(r, &b, s)),
                None => {
                    let Some((_, resto)) = a.dividir(&b) else {
                        break;
                    };
                    (a, b) = (b, resto);
                }
            }
        }
        let Some((_, resto)) = a.dividir(&b) else {
            return a;
        };
        let (mut x, mut y) = (b.para_u64().unwrap_or(0), resto.para_u64().unwrap_or(0));
        while y != 0 {
            (x, y) = (y, x % y);
        }
        Self::novo(x)
    }

    /// `p·self + q·outro`, com p e q de sinais opostos, menores que a base em
    /// módulo, e resultado que não é negativo.
    fn combinar(&self, p: i64, outro: &Self, q: i64) -> Self {
        let base = BASE as i64;
        let mut vai = 0;
        let partes = self
            .partes
            .iter()
            .enumerate()
            .map(|(i, &a)| {
                let b = outro.partes.get(i).copied().unwrap_or(0);
                let t = p * i64::from(a) + q * i64::from(b) + vai;
                vai = t.div_euclid(base);
                t.rem_euclid(base) as u32
            })
            .collect();
        Self::de_partes(partes)
    }

    /// `self ÷ divisor` no `f64` mais próximo, com empate para o par, e se ele é
    /// o quociente exato. Dá ∞ acima da faixa. O divisor não pode ser zero.
    pub(crate) fn razao(&self, divisor: &Self) -> (f64, bool) {
        const SEGURO: u64 = 1 << 53;
        if self.e_zero() {
            return (0.0, true);
        }
        if let (Some(a), Some(b)) = (self.para_u64(), divisor.para_u64())
            && a <= SEGURO
            && b <= SEGURO
        {
            // Os dois são exatos em f64, e a divisão do IEEE 754 arredonda certo.
            let quociente = a as f64 / b as f64;
            return (quociente, quociente.mul_add(b as f64, -(a as f64)) == 0.0);
        }
        let log2 = ((self.log10() - divisor.log10()) * std::f64::consts::LOG2_10).floor();
        if log2 > 1030.0 {
            return (f64::INFINITY, false);
        }
        if log2 < -1080.0 {
            return (0.0, false);
        }
        // Quociente inteiro com 64 a 68 bits: q ≈ (self ÷ divisor)·2ᵏ.
        let k = 65 - log2 as i32;
        let escala = Self::novo(2).potencia(k.unsigned_abs());
        let divisao = if k >= 0 {
            self.produto(&escala).dividir(divisor)
        } else {
            self.dividir(&divisor.produto(&escala))
        };
        let Some((q, resto)) = divisao.and_then(|(q, r)| Some((q.para_u128()?, r))) else {
            return (f64::NAN, false);
        };
        // Expoente do último bit: 53 bits, ou menos se o resultado é subnormal.
        let bits = (u128::BITS - q.leading_zeros()) as i32;
        let ultimo = (bits - 53 - k).max(-1074);
        let corte = (ultimo + k) as u32;
        if corte >= u128::BITS {
            return (0.0, false);
        }
        let (mut m, fora) = (q >> corte, q & ((1 << corte) - 1));
        let meio = 1_u128 << (corte - 1);
        let sobra = !resto.e_zero();
        if fora > meio || (fora == meio && (sobra || m & 1 == 1)) {
            m += 1;
        }
        (m as f64 * dois_elevado_a(ultimo), fora == 0 && !sobra)
    }

    /// O `f64` mais próximo, com empate para o par. `None` quando o valor passa
    /// do maior `f64`.
    #[must_use]
    pub fn para_f64(&self) -> Option<f64> {
        // `{:.0}` escreve todos os dígitos do maior f64. Comparar antes de
        // converter é preciso porque um valor pouco acima dele arredondaria
        // para baixo e pareceria caber.
        let maior = format!("{:.0}", f64::MAX);
        let texto = self.to_string();
        if (texto.len(), &texto) > (maior.len(), &maior) {
            return None;
        }
        // A leitura de decimal da biblioteca padrão é corretamente arredondada
        // para qualquer quantidade de dígitos.
        texto.parse().ok()
    }

    /// Quantidade de dígitos decimais. O zero tem um.
    #[must_use]
    pub fn digitos(&self) -> usize {
        match self.partes.last() {
            None => 1,
            Some(topo) => (self.partes.len() - 1) * DIGITOS_POR_PARTE + topo.ilog10() as usize + 1,
        }
    }

    /// Notação científica: mantissa com vírgula e `casas` decimais, e o expoente
    /// de dez. Arredonda a partir dos dígitos exatos, com o meio para cima.
    #[must_use]
    pub fn cientifica(&self, casas: usize) -> (String, usize) {
        let mut digitos = self.to_string().into_bytes();
        let mut expoente = digitos.len() - 1;
        let sobe = digitos.get(casas + 1).is_some_and(|&d| d >= b'5');
        digitos.resize(casas + 1, b'0');
        if sobe {
            match digitos.iter().rposition(|&d| d != b'9') {
                Some(i) => {
                    digitos[i] += 1;
                    digitos[i + 1..].fill(b'0');
                }
                // 9,99… vira 10,00…, isto é, 1,00… com um expoente a mais.
                None => {
                    digitos.fill(b'0');
                    digitos[0] = b'1';
                    expoente += 1;
                }
            }
        }
        let mut mantissa = String::with_capacity(casas + 2);
        for (i, &d) in digitos.iter().enumerate() {
            if i == 1 {
                mantissa.push(',');
            }
            mantissa.push(char::from(d));
        }
        (mantissa, expoente)
    }
}

/// 2ⁿ para n de −1074 a 1023, montado nos bits: `powi` perde os subnormais.
fn dois_elevado_a(n: i32) -> f64 {
    if n >= -1022 {
        f64::from_bits(((n + 1023) as u64) << 52)
    } else {
        f64::from_bits(1 << (n + 1074))
    }
}

/// Passos de Euclides que valem para todo par que comece por `a` e `b`: a matriz
/// `[p, q, r, s]` que leva (A, B) a (pA + qB, rA + sB). `None` se nenhum é seguro.
fn passos_de_euclides(mut a: i64, mut b: i64) -> Option<[i64; 4]> {
    let [mut p, mut q, mut r, mut s] = [1_i64, 0, 0, 1];
    loop {
        // O quociente só é certo se as duas pontas da incerteza o confirmam.
        let (baixo, alto) = (b + r, b + s);
        if baixo == 0 || alto == 0 {
            break;
        }
        let t = (a + p) / baixo;
        if t != (a + q) / alto || t >= BASE as i64 {
            break;
        }
        let (novo_r, novo_s) = (p - t * r, q - t * s);
        if novo_r.abs().max(novo_s.abs()) >= BASE as i64 {
            break;
        }
        (p, q, r, s) = (r, s, novo_r, novo_s);
        (a, b) = (b, a - t * b);
    }
    (q != 0).then_some([p, q, r, s])
}

impl Ord for Inteiro {
    fn cmp(&self, outro: &Self) -> Ordering {
        let tamanho = self.partes.len().cmp(&outro.partes.len());
        tamanho.then_with(|| self.partes.iter().rev().cmp(outro.partes.iter().rev()))
    }
}

impl PartialOrd for Inteiro {
    fn partial_cmp(&self, outro: &Self) -> Option<Ordering> {
        Some(self.cmp(outro))
    }
}

/// Faz `u -= q·v` e diz se o resultado ficou negativo (em complemento da base).
fn subtrair_multiplo(u: &mut [u32], v: &[u32], q: u64) -> bool {
    let mut vai = 0;
    let mut falta = 0;
    for (i, a) in u.iter_mut().enumerate() {
        let t = q * u64::from(v.get(i).copied().unwrap_or(0)) + vai;
        vai = t / BASE;
        let tira = t % BASE + falta;
        let atual = u64::from(*a);
        falta = u64::from(atual < tira);
        *a = (atual + falta * BASE - tira) as u32;
    }
    falta == 1
}

/// Faz `u += v`; o último "vai um" cancela o empréstimo que tornou `u` negativo.
fn somar_de_volta(u: &mut [u32], v: &[u32]) {
    let mut vai = 0;
    for (i, a) in u.iter_mut().enumerate() {
        let t = u64::from(*a) + u64::from(v.get(i).copied().unwrap_or(0)) + vai;
        *a = (t % BASE) as u32;
        vai = t / BASE;
    }
}

/// Todos os dígitos, sem separador.
impl fmt::Display for Inteiro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use fmt::Write;
        let mut texto = String::with_capacity(self.partes.len() * DIGITOS_POR_PARTE + 1);
        let mut partes = self.partes.iter().rev();
        write!(texto, "{}", partes.next().unwrap_or(&0))?;
        for parte in partes {
            write!(texto, "{parte:09}")?;
        }
        f.pad_integral(true, "", &texto)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn dez(expoente: u32) -> Inteiro {
        Inteiro::novo(10).potencia(expoente)
    }

    fn dois(expoente: u32) -> Inteiro {
        Inteiro::novo(2).potencia(expoente)
    }

    /// Gerador simples (LCG de Knuth, MMIX), para casos repetíveis.
    fn sorteio(estado: &mut u64) -> u64 {
        *estado = estado
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *estado >> 32
    }

    /// Partes aleatórias, com 0 e BASE − 1 frequentes: são elas que acionam as
    /// correções raras do algoritmo D.
    fn aleatorio(estado: &mut u64, tamanho: usize) -> Inteiro {
        let partes = (0..tamanho)
            .map(|_| match sorteio(estado) % 4 {
                0 => 0,
                1 => (BASE - 1) as u32,
                2 => (BASE / 2) as u32,
                _ => (sorteio(estado) % BASE) as u32,
            })
            .collect();
        Inteiro::de_partes(partes)
    }

    #[test]
    fn texto_e_digitos() {
        for v in [
            0,
            1,
            9,
            10,
            999_999_999,
            1_000_000_000,
            1_000_000_001,
            u64::MAX,
        ] {
            let i = Inteiro::novo(v);
            assert_eq!(i.to_string(), v.to_string());
            assert_eq!(i.digitos(), v.to_string().len());
        }
        assert_eq!(dez(3000).digitos(), 3001);
        assert_eq!(format!("{:>5}", Inteiro::novo(42)), "   42");
    }

    #[test]
    fn contas_contra_u128() {
        let mut e = 1;
        for _ in 0..20_000 {
            let (a, b) = (
                sorteio(&mut e) * sorteio(&mut e),
                sorteio(&mut e) << (sorteio(&mut e) % 32),
            );
            let (ia, ib) = (Inteiro::novo(a), Inteiro::novo(b));
            let (a, b) = (u128::from(a), u128::from(b));
            assert_eq!(ia.soma(&ib).to_string(), (a + b).to_string());
            assert_eq!(ia.produto(&ib).to_string(), (a * b).to_string());
        }
    }

    #[test]
    fn divisao_desfaz_o_produto() {
        let mut e = 7;
        let um = Inteiro::novo(1);
        for i in 0..20_000 {
            let a = aleatorio(&mut e, i % 13);
            let b = aleatorio(&mut e, 1 + i % 7);
            if b == Inteiro::novo(0) {
                assert_eq!(a.dividir_exato(&b), None);
                continue;
            }
            let p = a.produto(&b);
            assert_eq!(p.dividir_exato(&b), Some(a), "{p} ÷ {b}");
            if b != um {
                assert_eq!(p.soma(&um).dividir_exato(&b), None, "({p} + 1) ÷ {b}");
            }
        }
    }

    #[test]
    fn resto_e_subtracao() {
        let mut e = 3;
        for i in 0..20_000 {
            let (a, b) = (aleatorio(&mut e, i % 13), aleatorio(&mut e, 1 + i % 7));
            let Some((q, r)) = a.dividir(&b) else {
                assert!(b.e_zero());
                continue;
            };
            assert!(r < b, "{a} ÷ {b}: resto {r}");
            assert_eq!(q.produto(&b).soma(&r), a, "{a} ÷ {b}");
            assert_eq!(a.soma(&b).subtrair(&a), Some(b.clone()));
            assert_eq!(a.subtrair(&b).is_some(), a >= b);
        }
    }

    /// Contra Euclides com divisões inteiras, sem o atalho de Lehmer.
    #[test]
    fn mdc_contra_euclides() {
        let euclides = |a: &Inteiro, b: &Inteiro| {
            let (mut a, mut b) = (a.clone(), b.clone());
            while let Some((_, r)) = a.dividir(&b) {
                (a, b) = (b, r);
            }
            a
        };
        let mut e = 11;
        for i in 0..5000 {
            let comum = aleatorio(&mut e, i % 5);
            let a = aleatorio(&mut e, i % 11).produto(&comum);
            let b = aleatorio(&mut e, i % 8).produto(&comum);
            assert_eq!(a.mdc(&b), euclides(&a, &b), "mdc({a}; {b})");
        }
        // Fibonacci: o pior caso de Euclides, com todos os quocientes 1.
        let (mut a, mut b) = (Inteiro::novo(1), Inteiro::novo(1));
        for _ in 0..3000 {
            (a, b) = (b.clone(), a.soma(&b));
        }
        assert!(a.mdc(&b).e_um());
        assert_eq!(dez(50).mdc(&dois(70)), dois(50));
    }

    #[test]
    fn raiz_so_de_quadrado_perfeito() {
        let mut e = 5;
        for i in 0..2000 {
            let a = aleatorio(&mut e, i % 9);
            let quadrado = a.produto(&a);
            assert_eq!(quadrado.raiz_exata(), Some(a.clone()));
            if !a.e_zero() {
                assert_eq!(quadrado.soma(&Inteiro::novo(1)).raiz_exata(), None);
            }
        }
        for n in 0..5000_u64 {
            let r = n.isqrt();
            let esperado = (r * r == n).then(|| Inteiro::novo(r));
            assert_eq!(Inteiro::novo(n).raiz_exata(), esperado);
        }
    }

    #[test]
    fn razao_e_a_mais_proxima() {
        let um = Inteiro::novo(1);
        // Potências de dez, do estouro ao subnormal, contra a leitura do Rust.
        for k in -330..=310_i32 {
            for m in [1_u64, 3, 17, 4_940_656_458, 17_976_931_348_623_157] {
                let n = Inteiro::novo(m);
                let d = dez(k.unsigned_abs());
                let (obtido, _) = if k < 0 {
                    n.razao(&d)
                } else {
                    n.produto(&d).razao(&um)
                };
                let esperado: f64 = format!("{m}e{k}").parse().unwrap();
                assert_eq!(obtido, esperado, "{m}e{k}");
            }
        }
        // Empates no menor subnormal: metade vai para o par, que é zero.
        assert_eq!(um.razao(&dois(1075)), (0.0, false));
        assert_eq!(Inteiro::novo(3).razao(&dois(1075)), (1e-323, false));
        assert_eq!(um.razao(&dois(1074)), (5e-324, true));
        let maior = Inteiro::novo((1 << 53) - 1).produto(&dois(971));
        assert_eq!(maior.razao(&um), (f64::MAX, true));
        assert_eq!(maior.soma(&dois(969)).razao(&um), (f64::MAX, false));
        assert_eq!(maior.soma(&dois(970)).razao(&um), (f64::INFINITY, false));
        assert_eq!(dois(60).razao(&um), (2_f64.powi(60), true));
        assert!(!um.razao(&Inteiro::novo(3)).1);
    }

    #[test]
    fn potencia_nas_bordas() {
        assert_eq!(Inteiro::novo(0).potencia(0), Inteiro::novo(1));
        assert_eq!(Inteiro::novo(0).potencia(5), Inteiro::novo(0));
        assert_eq!(dois(63), Inteiro::novo(1 << 63));
        assert_eq!(dez(27).to_string(), format!("1{}", "0".repeat(27)));
    }

    #[test]
    fn f64_com_empate_para_o_par() {
        let dois53 = 1_u64 << 53;
        let f = |v| Inteiro::novo(v).para_f64().unwrap();
        assert_eq!(f(0), 0.0);
        assert_eq!(f(dois53 + 1), dois53 as f64);
        assert_eq!(f(dois53 + 3), (dois53 + 4) as f64);
        // Um a mais que o empate, longe do começo do número: sobe.
        let empate = dois(1000).soma(&dois(947));
        assert_eq!(empate.para_f64(), Some(2_f64.powi(1000)));
        let acima = empate.soma(&Inteiro::novo(1)).para_f64();
        assert_eq!(acima, Some(2_f64.powi(1000) + 2_f64.powi(948)));
    }

    #[test]
    fn f64_no_limite() {
        let maior = Inteiro::novo((1 << 53) - 1).produto(&dois(971));
        assert_eq!(maior.para_f64(), Some(f64::MAX));
        assert_eq!(maior.soma(&Inteiro::novo(1)).para_f64(), None);
        assert_eq!(dois(1024).para_f64(), None);
        assert_eq!(dez(308).para_f64(), Some(1e308));
        assert_eq!(dez(309).para_f64(), None);
    }

    #[test]
    fn cientifica_arredonda_os_digitos_exatos() {
        let c = |v: u64, casas| Inteiro::novo(v).cientifica(casas);
        let par = |m: &str, e| (m.to_owned(), e);
        assert_eq!(c(0, 2), par("0,00", 0));
        assert_eq!(c(7, 3), par("7,000", 0));
        assert_eq!(c(1234, 3), par("1,234", 3));
        assert_eq!(c(1234, 2), par("1,23", 3));
        assert_eq!(c(1250, 1), par("1,3", 3));
        assert_eq!(c(12499, 1), par("1,2", 4));
        assert_eq!(c(1995, 2), par("2,00", 3));
        assert_eq!(c(9994, 2), par("9,99", 3));
        assert_eq!(c(9995, 2), par("1,00", 4));
        assert_eq!(c(95, 0), par("1", 2));
        assert_eq!(c(94, 0), par("9", 1));
        assert_eq!(dez(3000).cientifica(4), par("1,0000", 3000));
    }
}
