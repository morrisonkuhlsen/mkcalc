//! Aritmética independente do núcleo: fração exata de qualquer tamanho e
//! número real com 256 bits. Simples e lenta de propósito; nada aqui usa
//! `nucleo`, para que um erro de lá não se esconda no esperado.

use std::cmp::Ordering;

/// Bits da mantissa de [`Real`]. As contas abaixo perdem no máximo uns 30.
const BITS: i64 = 256;

// ---------------------------------------------------------------- natural

/// Base 2³², da parte menor para a maior, sem zeros no topo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nat(Vec<u32>);

impl Nat {
    pub fn novo(mut v: u128) -> Self {
        let mut partes = Vec::new();
        while v > 0 {
            partes.push(v as u32);
            v >>= 32;
        }
        Self(partes)
    }

    fn u128(&self) -> Option<u128> {
        (self.0.len() <= 4).then(|| self.0.iter().rev().fold(0, |t, &p| t << 32 | u128::from(p)))
    }

    pub fn zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn bits(&self) -> i64 {
        self.0.last().map_or(0, |topo| {
            self.0.len() as i64 * 32 - i64::from(topo.leading_zeros())
        })
    }

    fn bit(&self, i: i64) -> bool {
        self.0[(i / 32) as usize] >> (i % 32) & 1 == 1
    }

    fn aparar(mut self) -> Self {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        self
    }

    fn comparar(&self, o: &Self) -> Ordering {
        (self.0.len().cmp(&o.0.len())).then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }

    fn mais(&self, o: &Self) -> Self {
        let mut vai = 0_u64;
        let mut saida = Vec::with_capacity(self.0.len().max(o.0.len()) + 1);
        for i in 0..self.0.len().max(o.0.len()) {
            let a = u64::from(self.0.get(i).copied().unwrap_or(0));
            vai += a + u64::from(o.0.get(i).copied().unwrap_or(0));
            saida.push(vai as u32);
            vai >>= 32;
        }
        saida.push(vai as u32);
        Self(saida).aparar()
    }

    /// `self -= o`, com `o` até `self`.
    fn tirar(&mut self, o: &Self) {
        let mut falta = false;
        for i in 0..self.0.len() {
            let (a, x) = self.0[i].overflowing_sub(o.0.get(i).copied().unwrap_or(0));
            let (b, y) = a.overflowing_sub(u32::from(falta));
            self.0[i] = b;
            falta = x || y;
        }
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    pub fn vezes(&self, o: &Self) -> Self {
        let mut saida = vec![0_u32; self.0.len() + o.0.len()];
        for (i, &a) in self.0.iter().enumerate() {
            let mut vai = 0_u64;
            for (d, &b) in saida[i..].iter_mut().zip(&o.0) {
                vai += u64::from(a) * u64::from(b) + u64::from(*d);
                *d = vai as u32;
                vai >>= 32;
            }
            saida[i + o.0.len()] = vai as u32;
        }
        Self(saida).aparar()
    }

    /// Multiplica por 2ⁿ; com n negativo, corta os bits de baixo.
    fn desloca(&self, n: i64) -> Self {
        let (partes, resto) = ((n.unsigned_abs() / 32) as usize, n.unsigned_abs() % 32);
        if n >= 0 {
            let mut saida = vec![0; partes];
            let mut vai = 0_u64;
            for &p in &self.0 {
                vai |= u64::from(p) << resto;
                saida.push(vai as u32);
                vai >>= 32;
            }
            saida.push(vai as u32);
            return Self(saida).aparar();
        }
        let parte = |i: usize| u64::from(self.0.get(i).copied().unwrap_or(0));
        let saida = (partes..self.0.len())
            .map(|i| ((parte(i) | parte(i + 1) << 32) >> resto) as u32)
            .collect();
        Self(saida).aparar()
    }

    /// Quociente e resto, bit a bit, como no papel em base 2.
    pub fn dividir(&self, d: &Self) -> (Self, Self) {
        assert!(!d.zero());
        if let (Some(a), Some(b)) = (self.u128(), d.u128()) {
            return (Self::novo(a / b), Self::novo(a % b));
        }
        let passos = (self.bits() - d.bits() + 1).max(0);
        let mut resto = self.desloca(-passos);
        let mut quociente = vec![0_u32; (passos / 32 + 1) as usize];
        for i in (0..passos).rev() {
            resto = resto.desloca(1);
            if self.bit(i) {
                resto = resto.mais(&Self(vec![1]));
            }
            if resto.comparar(d) != Ordering::Less {
                resto.tirar(d);
                quociente[(i / 32) as usize] |= 1 << (i % 32);
            }
        }
        (Self(quociente).aparar(), resto)
    }

    fn por_pequeno(&self, d: u32) -> Self {
        let mut resto = 0_u64;
        let mut saida = self.0.clone();
        for p in saida.iter_mut().rev() {
            resto = resto << 32 | u64::from(*p);
            *p = (resto / u64::from(d)) as u32;
            resto %= u64::from(d);
        }
        Self(saida).aparar()
    }

    fn potencia(&self, n: u32) -> Self {
        (0..n).fold(Self::novo(1), |t, _| t.vezes(self))
    }

    fn mdc(&self, o: &Self) -> Self {
        let (mut a, mut b) = (self.clone(), o.clone());
        while !b.zero() {
            let resto = a.dividir(&b).1;
            a = b;
            b = resto;
        }
        a
    }
}

// ----------------------------------------------------------------- fração

/// Fração irredutível com denominador positivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Racional {
    pub negativo: bool,
    pub p: Nat,
    pub q: Nat,
}

impl Racional {
    pub fn novo(p: i128, q: u128) -> Self {
        Self::reduzir(p < 0, &Nat::novo(p.unsigned_abs()), &Nat::novo(q))
    }

    fn reduzir(negativo: bool, p: &Nat, q: &Nat) -> Self {
        let d = p.mdc(q);
        Self {
            negativo: negativo && !p.zero(),
            p: p.dividir(&d).0,
            q: q.dividir(&d).0,
        }
    }

    pub fn zero(&self) -> bool {
        self.p.zero()
    }

    pub fn oposto(mut self) -> Self {
        self.negativo = !self.negativo && !self.zero();
        self
    }

    pub fn mais(&self, o: &Self) -> Self {
        let (a, b) = (self.p.vezes(&o.q), o.p.vezes(&self.q));
        let q = self.q.vezes(&o.q);
        if self.negativo == o.negativo {
            return Self::reduzir(self.negativo, &a.mais(&b), &q);
        }
        let (sinal, mut maior, menor) = if a.comparar(&b) == Ordering::Less {
            (o.negativo, b, a)
        } else {
            (self.negativo, a, b)
        };
        maior.tirar(&menor);
        Self::reduzir(sinal, &maior, &q)
    }

    pub fn vezes(&self, o: &Self) -> Self {
        Self::reduzir(
            self.negativo != o.negativo,
            &self.p.vezes(&o.p),
            &self.q.vezes(&o.q),
        )
    }

    /// 1 ÷ self; não chame com zero.
    pub fn inverso(self) -> Self {
        Self {
            negativo: self.negativo,
            p: self.q,
            q: self.p,
        }
    }

    pub fn potencia(&self, n: u32) -> Self {
        Self {
            negativo: self.negativo && n % 2 == 1,
            p: self.p.potencia(n),
            q: self.q.potencia(n),
        }
    }

    pub fn inteiro(&self) -> Option<i128> {
        let v = i128::try_from(self.p.u128()?).ok()?;
        (self.q == Nat::novo(1)).then_some(if self.negativo { -v } else { v })
    }

    pub fn real(&self) -> Real {
        if self.zero() {
            return Real::zero();
        }
        let s = BITS + 1 + self.q.bits() - self.p.bits();
        let (p, q) = (self.p.desloca(s.max(0)), self.q.desloca((-s).max(0)));
        Real::novo(self.negativo, p.dividir(&q).0, -s)
    }

    /// O `f64` mais próximo, empate para o par. Só para valor longe dos limites.
    pub fn f64_mais_proximo(&self) -> f64 {
        if self.zero() {
            return 0.0;
        }
        let s = 64 + self.q.bits() - self.p.bits();
        let (p, q) = (self.p.desloca(s.max(0)), self.q.desloca((-s).max(0)));
        let (quociente, resto) = p.dividir(&q);
        // Um bit a mais no fim diz se sobrou alguma coisa.
        let inteiro = quociente.u128().unwrap() << 1 | u128::from(!resto.zero());
        // A conversão de u128 é a mais próxima, com empate para o par.
        let valor = escalar(inteiro as f64, -s - 1);
        if self.negativo { -valor } else { valor }
    }

    /// O visor certo com 10 algarismos: `0,1`, `−1,5e−20`. No empate exato
    /// valem os dois lados, porque o ESPEC não diz para onde arredondar.
    pub fn visor(&self) -> Vec<String> {
        if self.zero() {
            return vec!["0".to_owned()];
        }
        let dez = Nat::novo(10);
        let mut e = self.f64_mais_proximo().abs().log10().floor() as i32;
        loop {
            let p = self.p.vezes(&dez.potencia((9 - e).max(0) as u32));
            let q = self.q.vezes(&dez.potencia((e - 9).max(0) as u32));
            let (m, resto) = p.dividir(&q);
            let m = m.u128().unwrap();
            if m < 1_000_000_000 {
                e -= 1;
                continue;
            }
            if m >= 10_000_000_000 {
                e += 1;
                continue;
            }
            return match resto.desloca(1).comparar(&q) {
                Ordering::Less => vec![escrever(self.negativo, m, e)],
                Ordering::Greater => vec![escrever(self.negativo, m + 1, e)],
                Ordering::Equal => vec![
                    escrever(self.negativo, m, e),
                    escrever(self.negativo, m + 1, e),
                ],
            };
        }
    }
}

/// `m`, com dez algarismos, vezes 10^(e−9), no formato do visor.
fn escrever(negativo: bool, m: u128, e: i32) -> String {
    let (m, e) = if m == 10_000_000_000 {
        (m / 10, e + 1)
    } else {
        (m, e)
    };
    let digitos = m.to_string();
    let juntar = |inteiro: &str, decimais: &str| {
        let decimais = decimais.trim_end_matches('0');
        let virgula = if decimais.is_empty() { "" } else { "," };
        format!("{inteiro}{virgula}{decimais}")
    };
    let corpo = if (0..10).contains(&e) {
        let (inteiro, decimais) = digitos.split_at(e as usize + 1);
        juntar(inteiro, decimais)
    } else if (-5..0).contains(&e) {
        let zeros = "0".repeat(e.unsigned_abs() as usize - 1);
        juntar("0", &format!("{zeros}{digitos}"))
    } else {
        format!("{}e{e}", juntar(&digitos[..1], &digitos[1..])).replace('-', "−")
    };
    format!("{}{corpo}", if negativo { "−" } else { "" })
}

/// v·2ⁿ em dois passos, para que 2ⁿ sozinho não saia da faixa.
fn escalar(v: f64, n: i64) -> f64 {
    let dois_a = |n: i64| f64::from_bits(((n + 1023) as u64) << 52);
    v * dois_a(n / 2) * dois_a(n - n / 2)
}

// ------------------------------------------------------------------- real

/// ±m·2ˣ, com m de até [`BITS`] bits, cortado para baixo.
#[derive(Debug, Clone)]
pub struct Real {
    pub negativo: bool,
    m: Nat,
    x: i64,
}

impl Real {
    fn novo(negativo: bool, m: Nat, x: i64) -> Self {
        let sobra = (m.bits() - BITS).max(0);
        if sobra == 0 {
            return Self { negativo, m, x };
        }
        Self {
            negativo,
            m: m.desloca(-sobra),
            x: x + sobra,
        }
    }

    pub fn zero() -> Self {
        Self::novo(false, Nat(Vec::new()), 0)
    }

    pub fn natural(n: u32) -> Self {
        Self::novo(false, Nat::novo(n.into()), 0)
    }

    /// Exato: todo f64 finito é um inteiro vezes potência de dois.
    pub fn de_f64(v: f64) -> Self {
        let bits = v.abs().to_bits();
        let (e, m) = ((bits >> 52) as i64, bits & ((1 << 52) - 1));
        let (m, e) = if e == 0 { (m, 1) } else { (m | 1 << 52, e) };
        Self::novo(v < 0.0, Nat::novo(m.into()), e - 1075)
    }

    pub fn nulo(&self) -> bool {
        self.m.zero()
    }

    /// |self| < 2^topo, e pelo menos a metade disso.
    pub fn topo(&self) -> i64 {
        if self.nulo() {
            -1_000_000
        } else {
            self.m.bits() + self.x
        }
    }

    pub fn aproximado(&self) -> f64 {
        let t = self.topo();
        if t < -1021 {
            return 0.0;
        }
        if t > 1023 {
            return if self.negativo {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            };
        }
        let corte = self.m.bits() - 64;
        let m = self.m.desloca(-corte).u128().unwrap() as f64;
        let v = escalar(m, t - 64);
        if self.negativo { -v } else { v }
    }

    pub fn oposto(mut self) -> Self {
        self.negativo = !self.negativo;
        self
    }

    pub fn modulo(mut self) -> Self {
        self.negativo = false;
        self
    }

    fn dobrar(mut self, vezes: i64) -> Self {
        self.x += vezes;
        self
    }

    pub fn mais(&self, o: &Self) -> Self {
        let (a, b) = if self.topo() >= o.topo() {
            (self, o)
        } else {
            (o, self)
        };
        if b.nulo() || a.topo() - b.topo() > BITS + 40 {
            return a.clone();
        }
        let x = a.x.min(b.x);
        let (mut ma, mut mb) = (a.m.desloca(a.x - x), b.m.desloca(b.x - x));
        if a.negativo == b.negativo {
            return Self::novo(a.negativo, ma.mais(&mb), x);
        }
        let mut sinal = a.negativo;
        if ma.comparar(&mb) == Ordering::Less {
            std::mem::swap(&mut ma, &mut mb);
            sinal = b.negativo;
        }
        ma.tirar(&mb);
        Self::novo(sinal, ma, x)
    }

    pub fn menos(&self, o: &Self) -> Self {
        self.mais(&o.clone().oposto())
    }

    pub fn vezes(&self, o: &Self) -> Self {
        Self::novo(
            self.negativo != o.negativo,
            self.m.vezes(&o.m),
            self.x + o.x,
        )
    }

    pub fn dividido(&self, o: &Self) -> Self {
        if self.nulo() {
            return Self::zero();
        }
        let s = (BITS + 1 + o.m.bits() - self.m.bits()).max(0);
        Self::novo(
            self.negativo != o.negativo,
            self.m.desloca(s).dividir(&o.m).0,
            self.x - s - o.x,
        )
    }

    fn por_pequeno(&self, d: u32) -> Self {
        // Mantissa cheia antes de dividir: 1 ÷ 3 com um bit só daria 0.
        let s = BITS + 32 - self.m.bits();
        Self::novo(self.negativo, self.m.desloca(s).por_pequeno(d), self.x - s)
    }

    /// Newton a partir da raiz em f64: 53, 106, 212, 424 bits.
    pub fn raiz(&self) -> Self {
        if self.nulo() {
            return Self::zero();
        }
        let par = self.topo() / 2 * 2;
        let reduzido = self.clone().dobrar(-par);
        let mut y = Self::de_f64(reduzido.aproximado().sqrt());
        for _ in 0..3 {
            y = y.mais(&reduzido.dividido(&y)).dobrar(-1);
        }
        y.dobrar(par / 2)
    }

    /// eˣ = (e^(x/2ˢ))^(2ˢ), com a série de Taylor em |x/2ˢ| < 2⁻¹².
    pub fn exp(&self) -> Self {
        let s = (self.topo() + 12).max(0);
        let r = self.clone().dobrar(-s);
        let mut termo = Self::natural(1);
        let mut soma = termo.clone();
        for k in 1..60 {
            termo = termo.vezes(&r).por_pequeno(k);
            if termo.topo() < -BITS - 8 {
                break;
            }
            soma = soma.mais(&termo);
        }
        (0..s).fold(soma, |t, _| t.vezes(&t))
    }

    /// Halley sobre eʸ = x, a partir do ln em f64: o erro é elevado ao cubo.
    pub fn ln(&self) -> Self {
        let mut y = Self::de_f64(self.aproximado().ln());
        for _ in 0..3 {
            let e = y.exp();
            let correcao = self.menos(&e).dividido(&self.mais(&e)).dobrar(1);
            y = y.mais(&correcao);
        }
        y
    }

    pub fn pi() -> Self {
        // OEIS A000796, 77 casas: 256 bits.
        let digitos =
            "314159265358979323846264338327950288419716939937510582097494459230781640628620";
        let dez = Nat::novo(10);
        let p = digitos.bytes().fold(Nat(Vec::new()), |t, b| {
            t.vezes(&dez).mais(&Nat::novo((b - b'0').into()))
        });
        Racional {
            negativo: false,
            p,
            q: dez.potencia(digitos.len() as u32 - 1),
        }
        .real()
    }

    /// Acumulada da normal padrão. Só para |x| até 1000.
    pub fn phi(&self) -> Self {
        let quadrado = self.vezes(self);
        let densidade = quadrado
            .clone()
            .dobrar(-1)
            .oposto()
            .exp()
            .dividido(&Self::pi().dobrar(1).raiz());
        if self.topo() <= 2 {
            // DLMF 7.6.2: 1/2 + φ(x)·(x + x³/3 + x⁵/15 + ⋯), |x| < 4.
            let mut termo = self.clone();
            let mut soma = termo.clone();
            let mut k = 3;
            while termo.topo() > -BITS - 8 && k < 2000 {
                termo = termo.vezes(&quadrado).por_pequeno(k);
                soma = soma.mais(&termo);
                k += 2;
            }
            return Self::natural(1).dobrar(-1).mais(&densidade.vezes(&soma));
        }
        // DLMF 7.9.3: P(Z > x) = φ(x)/(x + 1/(x + 2/(x + ⋯))), pelos convergentes
        // h/k de baixo para cima num par (numerador, denominador), sem dividir.
        let x = self.clone().modulo();
        let niveis = (80.0 / x.aproximado()).powi(2) as u32 + 20;
        let (mut h, mut k) = (x.clone(), Self::natural(1));
        for n in (1..niveis).rev() {
            (h, k) = (x.vezes(&h).mais(&Self::natural(n).vezes(&k)), h);
        }
        let cauda = densidade.vezes(&k).dividido(&h);
        if self.negativo {
            cauda
        } else {
            Self::natural(1).menos(&cauda)
        }
    }
}
