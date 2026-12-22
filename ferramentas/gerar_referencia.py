#!/usr/bin/env python3
"""Gera os valores de referência em referencia/*.tsv.

Distribuições: mpmath com 60 dígitos. Dados, inferência e matrizes: SciPy/NumPy.
Dependências: pip install mpmath scipy numpy
Só rode de propósito: mudar a referência muda o que o projeto considera certo.
"""
import hashlib, math, pathlib
import mpmath as mp
import numpy as np
from scipy import stats as st

mp.mp.dps = 60
OUT = pathlib.Path(__file__).resolve().parent.parent / "referencia"
OUT.mkdir(exist_ok=True)
s = lambda v: mp.nstr(mp.mpf(v), 17, min_fixed=-5, max_fixed=17) if not isinstance(v, (int, np.integer)) else str(int(v))
linhas = {}

def num(arq, f, args, esp, tol):
    esp = list(np.ravel(esp)) if isinstance(esp, (list, tuple, np.ndarray)) else [esp]
    linhas.setdefault(arq, []).append("\t".join([f, " ".join(str(a) for a in args), " ".join(s(e) for e in esp), tol]))

# ---------- fase 1 ----------
E = "f1_exato.tsv"
def exato(f, args, v): linhas.setdefault(E, []).append("\t".join([f, " ".join(map(str, args)), str(v)]))
fat, C = math.factorial, math.comb
for n in (0, 1, 5, 10, 20, 21, 34, 35, 100, 170, 171, 1000): exato("fat", [n], fat(n))
for n, k in ((5, 2), (10, 0), (10, 10), (3, 5), (52, 5), (1000, 500)): exato("arr", [n, k], math.perm(n, k))
for n, k in ((5, 2), (60, 6), (3, 5), (0, 0), (100, 50), (1000, 500)): exato("comb", [n, k], C(n, k))
for n, k in ((5, 2), (1, 7), (10, 0), (100, 50)): exato("rep", [n, k], C(n + k - 1, k))
for n, k in ((5, 2), (0, 0), (0, 3), (2, 100), (1000, 1000)): exato("pot", [n, k], n ** k)
for n in (1, 5, 30): exato("circ", [n], fat(n - 1))
for r in ((2, 3, 1), (0, 0, 0), (50, 30, 20)): exato("pr", r, fat(sum(r)) // (fat(r[0]) * fat(r[1]) * fat(r[2])))
des = [1, 0]
for i in range(2, 1001): des.append((i - 1) * (des[-1] + des[-2]))
for n in (0, 1, 2, 5, 20, 1000): exato("des", [n], des[n])
S = [1]
tab = {0: S}
for i in range(1, 201):
    S = [(S[m - 1] if m else 0) + m * (S[m] if m < len(S) else 0) for m in range(i + 1)]; tab[i] = S
for n, k in ((0, 0), (5, 2), (5, 6), (10, 4), (200, 100)): exato("sti", [n, k], tab[n][k] if k <= n else 0)
for n in (0, 1, 5, 30, 500): exato("cat", [n], C(2 * n, n) // (n + 1))

X = "f1_expressao.tsv"
def ex(e, v, tol="1e-12"): linhas.setdefault(X, []).append("\t".join([e, v if v == "ERRO" else s(v), tol]))
for e, v in (("2+3×4", 14), ("(2+3)×4", 20), ("10−4−3", 3), ("8÷4÷2", 1), ("2^3^2", 512), ("−2^2", -4), ("(−2)^2", 4), ("2^−1", mp.mpf(1) / 2),
             ("5!÷3!", 20), ("3!!", 720), ("2π", 2 * mp.pi), ("2(3+1)", 8), ("0,1+0,2", mp.mpf("0.3")), (",5×2", 1), ("√(9)+ln(e)", 4), ("exp(1)", mp.e),
             ("C(5;2)×C(4;1)÷C(9;3)", mp.mpf(40) / 84), ("A(5;2)", 20), ("CR(5;2)", 15), ("C(3;5)", 0), ("Φ(1,96)", mp.ncdf(mp.mpf("1.96"))), ("Φ(−8)", mp.ncdf(-8)),
             ("C(5;2", 10), ("1+", "ERRO"), ("1÷0", "ERRO"), ("(1+2))", "ERRO"), ("C(5)", "ERRO"), ("(−3)!", "ERRO"), ("2,5!", "ERRO"), ("√(−1)", "ERRO"), ("ln(0)", "ERRO"), ("", "ERRO"), ("2×÷3", "ERRO")): ex(e, v)

# ---------- fase 2 ----------
D = "f2_numerico.tsv"; m = mp.mpf
gP = lambda a, x: mp.gammainc(a, 0, x, regularized=True)
gQ = lambda a, x: mp.gammainc(a, x, mp.inf, regularized=True)
bI = lambda a, b, x: mp.betainc(a, b, 0, x, regularized=True)
def tcdf(x, v):
    h = bI(v / 2, m(1) / 2, v / (v + x * x)) / 2
    return (h, 1 - h) if x < 0 else (1 - h, h)
cont = {
 "N": (lambda x, u, o: mp.npdf(x, u, o), lambda x, u, o: (mp.ncdf((x - u) / o), mp.ncdf((u - x) / o)), [((0, 1), (-8, -1.96, 0, 1, 1.96, 5, 8, 20)), ((100, 15), (70, 130))]),
 "t": (lambda x, v: mp.gamma((v + 1) / 2) / (mp.sqrt(v * mp.pi) * mp.gamma(v / 2)) * (1 + x * x / v) ** (-(v + 1) / 2), tcdf, [((1,), (-3, 0, 12.7)), ((10,), (-2.228, 1, 2.228, 15)), ((200,), (1.97, 6)), ((48.168,), (2.4417,))]),
 "Q": (lambda x, v: x ** (v / 2 - 1) * mp.exp(-x / 2) / (2 ** (v / 2) * mp.gamma(v / 2)), lambda x, v: (gP(v / 2, x / 2), gQ(v / 2, x / 2)), [((1,), (0.01, 3.841)), ((5,), (1, 11.07, 80)), ((300,), (250, 400))]),
 "F": (lambda x, a, b: mp.sqrt((a * x) ** a * b ** b / (a * x + b) ** (a + b)) / (x * mp.beta(a / 2, b / 2)), lambda x, a, b: (bI(a / 2, b / 2, a * x / (a * x + b)), bI(b / 2, a / 2, b / (a * x + b))), [((3, 20), (0.5, 3.098, 40)), ((24, 29), (1.306,)), ((1, 1), (161.4,))]),
 "U": (lambda x, a, b: 1 / (b - a) if a <= x <= b else m(0), lambda x, a, b: (lambda u: (u, 1 - u))(min(m(1), max(m(0), (x - a) / (b - a)))), [((0, 1), (0.3,)), ((-2, 6), (-3, 1, 9))]),
 "E": (lambda x, l: l * mp.exp(-l * x), lambda x, l: (-mp.expm1(-l * x), mp.exp(-l * x)), [((1,), (1e-9, 1, 50)), ((0.2,), (3,))]),
 "G": (lambda x, a, b: b ** a * x ** (a - 1) * mp.exp(-b * x) / mp.gamma(a), lambda x, a, b: (gP(a, b * x), gQ(a, b * x)), [((2, 1), (0.5, 2, 40)), ((0.5, 2), (0.1,)), ((150, 3), (45, 65))]),
 "B": (lambda x, a, b: x ** (a - 1) * (1 - x) ** (b - 1) / mp.beta(a, b), lambda x, a, b: (bI(a, b, x), bI(b, a, 1 - x)), [((2, 5), (0.01, 0.3, 0.95)), ((0.5, 0.5), (0.2,)), ((200, 300), (0.4, 0.5))]),
 "L": (lambda x, u, o: mp.npdf(mp.log(x), u, o) / x, lambda x, u, o: (mp.ncdf((mp.log(x) - u) / o), mp.ncdf((u - mp.log(x)) / o)), [((0, 0.5), (0.2, 1, 8))]),
 "W": (lambda x, k, l: k / l * (x / l) ** (k - 1) * mp.exp(-(x / l) ** k), lambda x, k, l: (-mp.expm1(-(x / l) ** k), mp.exp(-(x / l) ** k)), [((1.5, 1), (0.001, 1, 9)), ((0.8, 3), (2,))]),
}
faixa = {"N": (-60, 60), "t": (-1e6, 1e6), "Q": (0, 1e4), "F": (0, 1e6), "U": (0, 1), "E": (0, 1e3), "G": (0, 1e4), "B": (0, 1), "L": (0, 1e4), "W": (0, 1e3)}
for d, (pdf, tails, casos) in cont.items():
    for p, xs in casos:
        q = [m(str(a)) for a in p]
        for x in xs:
            X_ = m(str(x)); a, b = tails(X_, *q)
            num(D, d + ".pdf", [*p, x], pdf(X_, *q), "1e-10"); num(D, d + ".cdf", [*p, x], a, "1e-10"); num(D, d + ".sf", [*p, x], b, "1e-10")
    p = casos[0][0]; q = [m(str(a)) for a in p]
    if d == "t": p, q = (10,), [m(10)]
    for pr in (0.001, 0.025, 0.5, 0.95, 0.999):
        lo, hi = map(m, faixa[d]); alvo = m(str(pr))
        for _ in range(110):
            c = (lo + hi) / 2
            if tails(c, *q)[0] < alvo: lo = c
            else: hi = c
        v = (lo + hi) / 2
        num(D, d + ".quantil", [*p, pr], 0 if abs(v) < 1e-20 else v, "1e-9")
B_ = mp.binomial
disc = {
 "Bin": (lambda k, n, p: B_(n, k) * p ** k * (1 - p) ** (n - k), lambda n, p: 0, lambda n, p: int(n), [((10, 0.3), (0, 3, 9)), ((1000, 0.5), (400, 500)), ((1000, 0.001), (5,))]),
 "P": (lambda k, l: mp.exp(-l) * l ** k / mp.factorial(k), lambda l: 0, None, [((4,), (0, 3, 25)), ((900,), (850, 1000))]),
 "Geo": (lambda k, p: p * (1 - p) ** (k - 1), lambda p: 1, None, [((0.2,), (1, 3, 60)), ((0.001,), (700,))]),
 "BN": (lambda k, r, p: B_(k - 1, r - 1) * p ** r * (1 - p) ** (k - r), lambda r, p: int(r), None, [((3, 0.4), (3, 6, 40)), ((200, 0.5), (420,))]),
 "H": (lambda k, N, K, n: B_(K, k) * B_(N - K, n - k) / B_(N, n), lambda N, K, n: max(0, int(n - N + K)), lambda N, K, n: int(min(K, n)), [((50, 10, 5), (0, 1, 4)), ((1000, 400, 100), (30, 50))]),
}
for d, (pmf, mn, mx, casos) in disc.items():
    for p, ks in casos:
        q = [m(str(a)) for a in p]
        for k in ks:
            cdf = mp.fsum(pmf(m(j), *q) for j in range(mn(*q), k + 1))
            sf = mp.fsum(pmf(m(j), *q) for j in range(k + 1, mx(*q) + 1)) if mx else 1 - cdf
            num(D, d + ".pmf", [*p, k], pmf(m(k), *q), "1e-10"); num(D, d + ".cdf", [*p, k], cdf, "1e-10"); num(D, d + ".sf", [*p, k], sf, "1e-10")
    p = casos[0][0]; q = [m(str(a)) for a in p]
    for pr in (0.025, 0.5, 0.95):
        k, F = mn(*q), m(0)
        while True:
            F += pmf(m(k), *q)
            if F >= m(str(pr)): break
            k += 1
        num(D, d + ".quantil", [*p, pr], k, "0")
for a in (0.5, 1, 5, 10.5, 171.5, 1e5): num(D, "ln_gama", [a], mp.loggamma(m(str(a))), "1e-12")

# ---------- fase 3 ----------
A3 = "f3_numerico.tsv"
for f, a, v in (("un", (0.4, 0.5, 0.2), 0.7), ("cond", (0.2, 0.5), 0.4), ("inter", (0.3, 0.5), 0.15), ("tot", (0.4, 0.9, 0.2), 0.48), ("bay", (0.4, 0.9, 0.2), 0.75), ("bay", (0.01, 0.95, 0.05), 0.0095 / 0.059), ("comp", (0.4,), 0.6), ("dif", (0.4, 0.2), 0.2), ("um", (0.4, 5), 1 - 0.6 ** 5), ("um", (1e-12, 10), 10e-12 - 45e-24), ("odds", (0.4,), 2 / 3)): num(A3, f, a, v, "1e-12")
xs, ps = np.array([0, 1, 2, 3]), np.array([.1, .3, .4, .2]); mu = (xs * ps).sum(); e2 = (xs ** 2 * ps).sum()
par = [v for t in zip(xs, ps) for v in t]
for f, v in (("va.E", mu), ("va.E2", e2), ("va.V", e2 - mu ** 2), ("va.DP", math.sqrt(e2 - mu ** 2)), ("va.H", -(ps * np.log2(ps)).sum())): num(A3, f, par, v, "1e-12")

# ---------- fase 4 ----------
A4 = "f4_numerico.tsv"
for x in ([12, 15, 11, 18, 15, 14, 21, 13, 15, 17, 12, 16], [1000000.1, 1000000.2, 1000000.3, 1000000.4], [0.5, 2.25, 9]):
    v = np.array(x, float); sd = v.std(ddof=1); q1, q2, q3 = np.quantile(v, [.25, .5, .75])
    for f, r in (("m", v.mean()), ("med", q2), ("s", sd), ("s2", v.var(ddof=1)), ("q1", q1), ("q3", q3), ("iq", q3 - q1), ("cv", sd / v.mean()), ("ep", sd / math.sqrt(len(v))), ("sp", v.std()), ("mg", st.gmean(v)), ("mh", st.hmean(v)), ("as", st.skew(v)), ("cu", st.kurtosis(v))):
        num(A4, "dad." + f, x, r, "1e-7" if x[0] > 1e5 else "1e-10")
num(A4, "dad.mo", [1, 2, 2, 3, 3], [2, 3], "0")
for x, y in (([1, 2, 3, 4, 5], [2.1, 3.9, 6.2, 7.8, 10.1]), ([3, 1, 4, 1, 5, 9, 2, 6], [2, 7, 1, 8, 2, 8, 1, 8])):
    r = st.linregress(x, y); n = len(x); a = [w for t in zip(x, y) for w in t]; res = np.array(y) - r.intercept - r.slope * np.array(x)
    for f, v in (("r", r.rvalue), ("b1", r.slope), ("b0", r.intercept), ("r2", r.rvalue ** 2), ("cov", np.cov(x, y)[0, 1]), ("rs", st.spearmanr(x, y).statistic), ("se", math.sqrt((res ** 2).sum() / (n - 2))), ("tb", r.slope / r.stderr), ("pb", r.pvalue)): num(A4, "reg." + f, a, v, "1e-9")
    num(A4, "reg.prever", [6, *a], r.intercept + 6 * r.slope, "1e-9")

# ---------- fase 5 (saída dos testes: estatística, p bilateral) ----------
A5 = "f5_numerico.tsv"; I = lambda f, a, v: num(A5, f, a, v, "1e-9")
z = st.norm.isf(.025); t = lambda g: st.t.isf(.025, g)
I("im", [52, 8, 25, 95], [52 - t(24) * 1.6, 52 + t(24) * 1.6])
w = st.binomtest(18, 25).proportion_ci(method="wilson"); I("ip", [18, 25, 95], [w.low, w.high])
I("iv", [8, 25, 95], [24 * 64 / st.chi2.isf(.025, 24), 24 * 64 / st.chi2.ppf(.025, 24)])
a, b = 64 / 25, 49 / 30; ep = math.sqrt(a + b); gl = (a + b) ** 2 / (a * a / 24 + b * b / 29)
I("idm", [52, 8, 25, 47, 7, 30, 95], [5 - t(gl) * ep, 5 + t(gl) * ep])
p1, p2 = 18 / 25, 12 / 30; e = math.sqrt(p1 * (1 - p1) / 25 + p2 * (1 - p2) / 30); I("idp", [18, 25, 12, 30, 95], [p1 - p2 - z * e, p1 - p2 + z * e])
I("tm", [52, 8, 25, 50], [1.25, 2 * st.t.sf(1.25, 24)])
zz = (p1 - .5) / .1; I("tp", [18, 25, .5], [zz, 2 * st.norm.sf(zz)])
q = 24 * 64 / 36; I("tv", [8, 25, 6], [q, 2 * min(st.chi2.cdf(q, 24), st.chi2.sf(q, 24))])
r = st.ttest_ind_from_stats(52, 8, 25, 47, 7, 30, equal_var=False); I("t2", [52, 8, 25, 47, 7, 30], [r.statistic, r.pvalue])
pc = 30 / 55; zz = (p1 - p2) / math.sqrt(pc * (1 - pc) * (1 / 25 + 1 / 30)); I("tp2", [18, 25, 12, 30], [zz, 2 * st.norm.sf(zz)])
F = 64 / 49; I("tf", [8, 25, 7, 30], [F, 2 * min(st.f.cdf(F, 24, 29), st.f.sf(F, 24, 29))])
I("nm", [8, 2, 95], math.ceil((z * 8 / 2) ** 2)); I("np", [.5, .03, 95], math.ceil(z * z * .25 / .0009))
c = 3 * 5 / 8; I("pw", [3, 8, 25, .05], st.norm.sf(z - c) + st.norm.cdf(-z - c)); I("dc", [52, 8, 25, 47, 7, 30], 5 / math.sqrt((24 * 64 + 29 * 49) / 53))

# ---------- fase 6 (matriz = linhas colunas elementos por linha) ----------
A6 = "f6_numerico.tsv"
M = lambda x: [*np.shape(x), *np.ravel(x).tolist()]; J = lambda f, a, v: num(A6, f, a, v, "1e-9")
P, Q = np.array([[2, 1], [1, 3]]), np.array([[1, 0], [2, 1]]); R = np.array([[2, 1, 0], [1, 3, 1], [0, 1, 4]]); K = np.array([[1, 2, 3], [4, 5, 6]])
J("add", M(P) + M(Q), P + Q); J("sub", M(P) + M(Q), P - Q); J("mul", M(P) + M(K), P @ K); J("tr", M(K), K.T)
for x in (P, R): J("inv", M(x), np.linalg.inv(x)); J("det", M(x), np.linalg.det(x)); J("eig", M(x), sorted(np.linalg.eigvalsh(x), reverse=True)); J("tc", M(x), np.trace(x))
J("eig_complexo", M([[0, -1], [1, 0]]), [0, 1, 0, -1]); J("rk", M([[1, 2, 3], [2, 4, 6], [1, 0, 1]]), 2); J("det", M([[1, 2], [2, 4]]), 0)
J("sol", M(R) + M([[1], [2], [3]]), np.linalg.solve(R, [1, 2, 3]))
o = [[20, 30], [35, 15]]; r = st.chi2_contingency(o, correction=False); J("chi", M(o), [r[0], r[1]])
g = [[6, 8, 4, 5], [8, 12, 9], [13, 9, 11, 8]]; r = st.f_oneway(*g); J("ano", [3, *map(len, g), *sum(g, [])], [r.statistic, r.pvalue])
c = np.array([[1, 2], [2, 1], [4, 5], [3, 7]]); J("cov", M(c), np.cov(c.T)); J("cor", M(c), np.corrcoef(c.T)); J("mk", M([[.9, .1], [.5, .5]]), [5 / 6, 1 / 6])

for a, l in linhas.items(): (OUT / a).write_text("\n".join(l) + "\n", encoding="utf-8")
(OUT / "SHA256SUMS").write_text("".join(f"{hashlib.sha256((OUT / a).read_bytes()).hexdigest()}  {a}\n" for a in sorted(linhas)))
for a in sorted(linhas): print(a, len(linhas[a]))
