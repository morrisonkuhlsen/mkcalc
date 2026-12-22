const f = (x, d) => {
  if (!isFinite(x)) return x > 0 ? '∞' : x < 0 ? '−∞' : 'indefinido';
  d = d || 7; const a = Math.abs(x); if (a < 1e-13) return '0';
  const t = a >= 1e10 || a < 1e-5 ? (+x.toPrecision(Math.min(d, 5))).toExponential() : String(+x.toPrecision(d));
  return t.replace('.', ',').replace('e+', 'e').replace(/-/g, '−');
};
const pr = (p) => p !== 0 && p < 1e-4 ? p.toExponential(4).replace('.', ',').replace('-', '−') : p.toFixed(7).replace('.', ',');
const need = (c, m) => { if (!c) throw new Error(m); };
const int = Number.isInteger, sum = (a) => a.reduce((x, y) => x + y, 0);
const nt = (z) => { const g = gam(0.5, z * z / 2); return z < 0 ? [g[1] / 2, 1 - g[1] / 2] : [1 - g[1] / 2, g[1] / 2]; };
const lc = (n, k) => lg(n + 1) - lg(k + 1) - lg(n - k + 1);
const pos = (...x) => x.every((v) => v > 0) || 'Os parâmetros precisam ser maiores que zero';
const un = (p) => p > 0 && p < 1;
const D = {
  N: { label: 'Normal', s: 'N', par: ['média μ', 'desvio σ'], def: ['0', '1'], ok: (p) => p[1] > 0 || 'O desvio σ precisa ser maior que zero',
    pdf: (x, p) => Math.exp(-0.5 * ((x - p[0]) / p[1]) ** 2) / (p[1] * Math.sqrt(2 * Math.PI)), tails: (x, p) => nt((x - p[0]) / p[1]), range: (p) => [p[0] - 4 * p[1], p[0] + 4 * p[1]], mom: (p) => [p[0], p[1]] },
  t: { label: 't de Student', s: 't', par: ['graus ν'], def: ['10'], ok: (p) => pos(p[0]),
    pdf: (x, p) => Math.exp(lg((p[0] + 1) / 2) - lg(p[0] / 2)) / Math.sqrt(p[0] * Math.PI) * (1 + x * x / p[0]) ** (-(p[0] + 1) / 2),
    tails: (x, p) => { const h = beta(p[0] / 2, 0.5, p[0] / (p[0] + x * x)) / 2; return x < 0 ? [h, 1 - h] : [1 - h, h]; }, range: () => [-5, 5], mom: (p) => [p[0] > 1 ? 0 : NaN, p[0] > 2 ? Math.sqrt(p[0] / (p[0] - 2)) : NaN] },
  Q: { label: 'Qui-quadrado', s: 'χ²', lo: 0, par: ['graus ν'], def: ['5'], ok: (p) => pos(p[0]),
    pdf: (x, p) => x <= 0 ? 0 : Math.exp((p[0] / 2 - 1) * Math.log(x) - x / 2 - p[0] / 2 * Math.LN2 - lg(p[0] / 2)), tails: (x, p) => gam(p[0] / 2, x / 2), range: (p) => [0, Math.ceil(p[0] + 4.5 * Math.sqrt(2 * p[0]) + 1)], mom: (p) => [p[0], Math.sqrt(2 * p[0])] },
  F: { label: 'F de Snedecor', s: 'F', lo: 0, par: ['graus ν₁', 'graus ν₂'], def: ['3', '20'], ok: (p) => pos(...p),
    pdf: (x, p) => x <= 0 ? 0 : Math.exp(lg((p[0] + p[1]) / 2) - lg(p[0] / 2) - lg(p[1] / 2) + p[0] / 2 * Math.log(p[0] / p[1]) + (p[0] / 2 - 1) * Math.log(x) - (p[0] + p[1]) / 2 * Math.log(1 + p[0] * x / p[1])),
    tails: (x, p) => x <= 0 ? [0, 1] : [beta(p[0] / 2, p[1] / 2, p[0] * x / (p[0] * x + p[1])), beta(p[1] / 2, p[0] / 2, p[1] / (p[0] * x + p[1]))], range: () => [0, 6],
    mom: (p) => [p[1] > 2 ? p[1] / (p[1] - 2) : NaN, p[1] > 4 ? Math.sqrt(2 * p[1] ** 2 * (p[0] + p[1] - 2) / (p[0] * (p[1] - 2) ** 2 * (p[1] - 4))) : NaN] },
  U: { label: 'Uniforme', s: 'U', par: ['mín.', 'máx.'], def: ['0', '1'], ok: (p) => p[1] > p[0] || 'O máximo precisa ser maior que o mínimo',
    pdf: (x, p) => x < p[0] || x > p[1] ? 0 : 1 / (p[1] - p[0]), tails: (x, p) => { const u = Math.min(1, Math.max(0, (x - p[0]) / (p[1] - p[0]))); return [u, 1 - u]; }, range: (p) => { const w = (p[1] - p[0]) / 4; return [p[0] - w, p[1] + w]; }, mom: (p) => [(p[0] + p[1]) / 2, (p[1] - p[0]) / Math.sqrt(12)] },
  E: { label: 'Exponencial', s: 'Exp', lo: 0, par: ['taxa λ'], def: ['1'], ok: (p) => pos(p[0]), pdf: (x, p) => x < 0 ? 0 : p[0] * Math.exp(-p[0] * x), tails: (x, p) => x <= 0 ? [0, 1] : [-Math.expm1(-p[0] * x), Math.exp(-p[0] * x)], range: (p) => [0, 6 / p[0]], mom: (p) => [1 / p[0], 1 / p[0]] },
  G: { label: 'Gama', s: 'Gama', lo: 0, par: ['forma α', 'taxa β'], def: ['2', '1'], ok: (p) => pos(...p), pdf: (x, p) => x <= 0 ? 0 : Math.exp(p[0] * Math.log(p[1]) + (p[0] - 1) * Math.log(x) - p[1] * x - lg(p[0])), tails: (x, p) => gam(p[0], p[1] * x), range: (p) => [0, (p[0] + 5 * Math.sqrt(p[0]) + 1) / p[1]], mom: (p) => [p[0] / p[1], Math.sqrt(p[0]) / p[1]] },
  B: { label: 'Beta', s: 'Beta', lo: 0, hi: 1, par: ['α', 'β'], def: ['2', '5'], ok: (p) => pos(...p), pdf: (x, p) => x <= 0 || x >= 1 ? 0 : Math.exp(lg(p[0] + p[1]) - lg(p[0]) - lg(p[1]) + (p[0] - 1) * Math.log(x) + (p[1] - 1) * Math.log(1 - x)), tails: (x, p) => [beta(p[0], p[1], x), beta(p[1], p[0], 1 - x)], range: () => [0, 1], mom: (p) => { const s = p[0] + p[1]; return [p[0] / s, Math.sqrt(p[0] * p[1] / (s * s * (s + 1)))]; } },
  L: { label: 'Log-normal', s: 'LogN', lo: 0, par: ['μ do log', 'σ do log'], def: ['0', '0.5'], ok: (p) => p[1] > 0 || 'O desvio σ precisa ser maior que zero', pdf: (x, p) => x <= 0 ? 0 : Math.exp(-0.5 * ((Math.log(x) - p[0]) / p[1]) ** 2) / (x * p[1] * Math.sqrt(2 * Math.PI)), tails: (x, p) => x <= 0 ? [0, 1] : nt((Math.log(x) - p[0]) / p[1]), range: (p) => [0, Math.exp(p[0] + 2.8 * p[1])], mom: (p) => { const m = Math.exp(p[0] + p[1] ** 2 / 2); return [m, m * Math.sqrt(Math.expm1(p[1] ** 2))]; } },
  W: { label: 'Weibull', s: 'Weib', lo: 0, par: ['forma k', 'escala λ'], def: ['1.5', '1'], ok: (p) => pos(...p), pdf: (x, p) => x <= 0 ? 0 : p[0] / p[1] * (x / p[1]) ** (p[0] - 1) * Math.exp(-((x / p[1]) ** p[0])), tails: (x, p) => { if (x <= 0) return [0, 1]; const h = (x / p[1]) ** p[0]; return [-Math.expm1(-h), Math.exp(-h)]; }, range: (p) => [0, p[1] * 6.5 ** (1 / p[0])], mom: (p) => { const g = (j) => Math.exp(lg(1 + j / p[0])); return [p[1] * g(1), p[1] * Math.sqrt(g(2) - g(1) ** 2)]; } },
  Bin: { label: 'Binomial', s: 'Bin', disc: 1, par: ['n', 'p'], def: ['10', '0.3'], ok: (p) => (int(p[0]) && p[0] > 0 && p[0] <= 1000 && un(p[1])) || 'Use n inteiro de 1 a 1000 e p entre 0 e 1',
    pdf: (k, p) => Math.exp(lc(p[0], k) + k * Math.log(p[1]) + (p[0] - k) * Math.log(1 - p[1])), min: () => 0, top: (p) => p[0], mom: (p) => [p[0] * p[1], Math.sqrt(p[0] * p[1] * (1 - p[1]))], form: (p) => 'C(' + p[0] + '; k) · ' + f(p[1]) + 'ᵏ · ' + f(1 - p[1]) + '^(' + p[0] + ' − k)' },
  P: { label: 'Poisson', s: 'Poi', disc: 1, inf: 1, par: ['taxa λ'], def: ['4'], ok: (p) => (p[0] > 0 && p[0] <= 1000) || 'A taxa λ precisa estar entre 0 e 1000', pdf: (k, p) => Math.exp(k * Math.log(p[0]) - p[0] - lg(k + 1)), min: () => 0, top: (p) => Math.ceil(p[0] + 40 * Math.sqrt(p[0]) + 60), mom: (p) => [p[0], Math.sqrt(p[0])], form: (p) => 'e^(−' + f(p[0]) + ') · ' + f(p[0]) + 'ᵏ / k!' },
  Geo: { label: 'Geométrica (tentativas até o 1º sucesso)', s: 'Geo', disc: 1, inf: 1, par: ['p'], def: ['0.2'], ok: (p) => (p[0] >= 0.001 && p[0] < 1) || 'p precisa estar entre 0,001 e 1', pdf: (k, p) => p[0] * (1 - p[0]) ** (k - 1), min: () => 1, top: (p) => Math.ceil(-40 / Math.log(1 - p[0])) + 1, mom: (p) => [1 / p[0], Math.sqrt(1 - p[0]) / p[0]], form: (p) => f(1 - p[0]) + '^(k − 1) · ' + f(p[0]) },
  BN: { label: 'Binomial negativa (tentativas até o r-ésimo sucesso)', s: 'BinN', disc: 1, inf: 1, par: ['r', 'p'], def: ['3', '0.4'], ok: (p) => (int(p[0]) && p[0] > 0 && p[0] <= 200 && p[1] >= 0.01 && p[1] < 1) || 'Use r inteiro de 1 a 200 e p entre 0,01 e 1', pdf: (k, p) => Math.exp(lc(k - 1, p[0] - 1) + p[0] * Math.log(p[1]) + (k - p[0]) * Math.log(1 - p[1])), min: (p) => p[0], top: (p) => Math.ceil(p[0] / p[1] + 45 * Math.sqrt(p[0]) / p[1] + 60), mom: (p) => [p[0] / p[1], Math.sqrt(p[0] * (1 - p[1])) / p[1]], form: (p) => 'C(k − 1; ' + (p[0] - 1) + ') · ' + f(p[1]) + '^' + p[0] + ' · ' + f(1 - p[1]) + '^(k − ' + p[0] + ')' },
  H: { label: 'Hipergeométrica', s: 'Hiper', disc: 1, par: ['total N', 'suc. K', 'amos. n'], def: ['50', '10', '5'], ok: (p) => (p.every((x) => int(x) && x >= 0) && p[0] <= 100000 && p[2] <= 2000 && p[1] <= p[0] && p[2] <= p[0] && p[2] > 0) || 'Use inteiros com K e n até N (n até 2000)', pdf: (k, p) => Math.exp(lc(p[1], k) + lc(p[0] - p[1], p[2] - k) - lc(p[0], p[2])), min: (p) => Math.max(0, p[2] - p[0] + p[1]), top: (p) => Math.min(p[1], p[2]), mom: (p) => { const q = p[1] / p[0]; return [p[2] * q, p[0] > 1 ? Math.sqrt(p[2] * q * (1 - q) * (p[0] - p[2]) / (p[0] - 1)) : 0]; }, form: (p) => 'C(' + p[1] + '; k) · C(' + (p[0] - p[1]) + '; ' + p[2] + ' − k) / C(' + p[0] + '; ' + p[2] + ')' }
};
const SIGN = { '<=': '≤', '<': '<', '>=': '≥', '>': '>', in: 'a…b' };
const FLIP = { '<=': '>', '>': '<=', '<': '>=', '>=': '<' };
const quant = (d, p, q, left) => {
  if (d.disc) { let F = 0; for (let k = d.min(p); k <= d.top(p); k++) { F += d.pdf(k, p); if (left ? F >= q - 1e-12 : 1 - F <= q + 1e-12) return k; } return d.top(p); }
  let [lo, hi] = d.range(p), w = hi - lo; const g = (x) => left ? d.tails(x, p)[0] < q : d.tails(x, p)[1] > q;
  if (d.hi === undefined) while (g(hi) && w < 1e15) { w *= 2; hi += w; }
  w = hi - lo; if (d.lo === undefined) while (!g(lo) && w < 1e15) { w *= 2; lo -= w; }
  for (let i = 0; i < 200; i++) { const m = (lo + hi) / 2; if (g(m)) lo = m; else hi = m; }
  const x = (lo + hi) / 2; return Math.abs(x) < 1e-12 ? 0 : x;
};
const ticksOf = (x0, x1, X) => [0, 1, 2, 3, 4].map((i) => { const x = x0 + (x1 - x0) * i / 4, l = X(x) / 10; return { left: l + '%', label: f(x, 4), shift: l < 2 ? '0' : l > 98 ? '-100%' : '-50%' }; });
const plotD = (d, p, hit) => {
  if (d.disc) {
    const [m, s] = d.mom(p), x0 = Math.max(d.min(p), Math.floor(m - 5 * s)), x1 = Math.min(d.top(p), Math.ceil(m + 5 * s + 1)), W = x1 - x0 + 1, X = (k) => (k - x0 + 0.5) / W * 1000, ys = [];
    for (let k = x0; k <= x1; k++) ys.push(d.pdf(k, p));
    const max = Math.max(...ys), w = 1000 / W; let area = '', rest = '';
    ys.forEach((y, i) => { const b = 'M' + (X(x0 + i) - w * 0.4).toFixed(2) + ' 339V' + (339 - y / max * 315).toFixed(2) + 'h' + (w * 0.8).toFixed(2) + 'V339Z'; if (hit.some(([a, c]) => x0 + i >= a && x0 + i <= c)) area += b; else rest += b; });
    const st = Math.max(1, Math.ceil((W - 1) / 5)), ticks = []; for (let k = x0; k <= x1; k += st) ticks.push({ left: X(k) / 10 + '%', label: String(k), shift: '-50%' });
    return { area, rest, ticks };
  }
  const [x0, x1] = d.range(p), W = x1 - x0, X = (x) => (x - x0) / W * 1000, e = W * 1e-3, pdf = (x) => d.pdf(Math.min(x1 - (d.hi !== undefined ? e : 0), Math.max(x0 + (d.lo !== undefined ? e : 0), x)), p);
  const xs = Array.from({ length: 241 }, (_, i) => x0 + W * i / 240), so = xs.map(pdf).sort((a, b) => a - b), max = Math.min(so[240], so[228] * 1.8 || Infinity);
  const line = (a, b) => [a, ...xs.filter((x) => x > a && x < b), b].map((x) => X(x).toFixed(2) + ' ' + (339 - Math.min(1, pdf(x) / max) * 315).toFixed(2)).join('L');
  let area = ''; for (const [a, b] of hit) { const l = Math.max(x0, a), h = Math.min(x1, b); if (h > l) area += 'M' + X(l).toFixed(2) + ' 339L' + line(l, h) + 'L' + X(h).toFixed(2) + ' 339Z'; }
  return { curve: 'M' + line(x0, x1), area, ticks: ticksOf(x0, x1, X) };
};
// contagem exata
const falling = (n, k) => { let v = 1n; for (let i = 0; i < k; i++) v *= BigInt(n - i); return v; };
const big = (v) => { const t = v.toLocaleString('pt-BR'); if (t.length <= 13) return t; const d = v.toString(), m = (Number(d.slice(0, 16).padEnd(16, '0')) / 1e15).toFixed(6); return m === '10.000000' ? '1,000000e' + d.length : m.replace('.', ',') + 'e' + (d.length - 1); };
const comb = (n, k) => k > n ? 0n : falling(n, k) / falling(k, k);
// matrizes
const T = (A) => A[0].map((_, j) => A.map((r) => r[j]));
const mul = (A, B) => A.map((r) => B[0].map((_, j) => sum(r.map((x, k) => x * B[k][j]))));
const elim = (M, cols) => {
  const A = M.map((r) => [...r]), sc = Math.max(1e-300, ...A.flat().map(Math.abs)); let det = 1, rank = 0;
  for (let c = 0; c < cols && rank < A.length; c++) {
    let b = rank; for (let i = rank; i < A.length; i++) if (Math.abs(A[i][c]) > Math.abs(A[b][c])) b = i;
    if (Math.abs(A[b][c]) < sc * 1e-12) { det = 0; continue; }
    if (b !== rank) { [A[b], A[rank]] = [A[rank], A[b]]; det = -det; }
    const pv = A[rank][c]; det *= pv; A[rank] = A[rank].map((x) => x / pv);
    for (let i = 0; i < A.length; i++) if (i !== rank) { const k = A[i][c]; A[i] = A[i].map((x, j) => x - k * A[rank][j]); }
    rank++;
  }
  return { A, det: rank < cols ? 0 : det, rank };
};
const eig = (A) => {
  const n = A.length;
  if (A.every((r, i) => r.every((x, j) => Math.abs(x - A[j][i]) < 1e-12))) {
    const M = A.map((r) => [...r]);
    for (let s = 0; s < 60; s++) for (let p = 0; p < n; p++) for (let q = p + 1; q < n; q++) if (Math.abs(M[p][q]) > 1e-15) {
      const th = 0.5 * Math.atan2(2 * M[p][q], M[q][q] - M[p][p]), c = Math.cos(th), z = Math.sin(th);
      for (let k = 0; k < n; k++) { const a = M[k][p], b = M[k][q]; M[k][p] = c * a - z * b; M[k][q] = z * a + c * b; }
      for (let k = 0; k < n; k++) { const a = M[p][k], b = M[q][k]; M[p][k] = c * a - z * b; M[q][k] = z * a + c * b; }
    }
    return M.map((r, i) => [r[i], 0]).sort((a, b) => b[0] - a[0]);
  }
  const c = [1]; let M = A.map((r) => r.map(() => 0));
  for (let k = 1; k <= n; k++) { M = mul(A, M).map((r, i) => r.map((x, j) => x + (i === j ? c[k - 1] : 0))); const AM = mul(A, M); c.push(-sum(AM.map((r, i) => r[i])) / k); }
  const m = ([a, b], [x, y]) => [a * x - b * y, a * y + b * x], R = 1 + Math.max(...c.map(Math.abs));
  let z = Array.from({ length: n }, (_, i) => [R * 0.5 * Math.cos(0.4 + 2 * Math.PI * i / n), R * 0.5 * Math.sin(0.4 + 2 * Math.PI * i / n)]);
  for (let it = 0; it < 500; it++) z = z.map((x, i) => { let v = [1, 0], w = [1, 0]; for (let k = 1; k <= n; k++) { v = m(v, x); v = [v[0] + c[k], v[1]]; } z.forEach((y, j) => { if (j !== i) w = m(w, [x[0] - y[0], x[1] - y[1]]); }); const q = w[0] ** 2 + w[1] ** 2 || 1e-300, u = m(v, [w[0] / q, -w[1] / q]); return [x[0] - u[0], x[1] - u[1]]; });
  return z.map(([a, b]) => [a, Math.abs(b) < 1e-6 * (1 + Math.abs(a)) ? 0 : b]).sort((a, b) => b[0] - a[0] || b[1] - a[1]);
};
const MD = { A: [[2, 1, 0, 0], [1, 3, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]], B: [[1, 0, 0, 0], [2, 1, 0, 0], [0, 0, 1, 0], [0, 0, 0, 1]] };
// expressão livre
const evalx = (src) => {
  const tk = src.replace(/Ans/g, '#').match(/\d+(?:,\d*)?|,\d+|CR|exp|ln|[^\s]/g) || []; let i = 0;
  const N = (t) => /^[\d,]/.test(t || ''), nat = (x) => { need(int(x) && x >= 0 && x <= 1000, 'Contagem pede inteiros de 0 a 1000'); return x; };
  const args = () => { need(tk[i] === '(', 'Falta abrir parêntese'); i++; const a = [ex()]; while (tk[i] === ';') { i++; a.push(ex()); } if (i < tk.length) { need(tk[i] === ')', 'Falta fechar parêntese'); i++; } return a; };
  const FN = { ln: (x) => { need(x > 0, 'ln pede número positivo'); return Math.log(x); }, exp: Math.exp, 'Φ': (x) => nt(x)[0], '√': (x) => { need(x >= 0, 'Raiz de número negativo'); return Math.sqrt(x); }, C: (n, k) => Number(comb(nat(n), nat(k))), A: (n, k) => nat(k) > nat(n) ? 0 : Number(falling(n, k)), CR: (n, k) => { need(nat(n) > 0, 'n precisa ser pelo menos 1'); return Number(comb(n + nat(k) - 1, k)); } };
  const prim = () => {
    const t = tk[i++]; need(t !== undefined, 'Continue a expressão');
    if (N(t)) return Number(t.replace(',', '.'));
    if (t === 'π') return Math.PI; if (t === 'e') return Math.E;
    if (t === '(') { i--; const a = args(); need(a.length === 1, 'Confira os parênteses'); return a[0]; }
    if (FN[t]) { const a = args(); need(a.length === FN[t].length, t + ' pede ' + FN[t].length + ' valor(es), separados por ;'); return FN[t](...a); }
    throw new Error('Não entendi: ' + t);
  };
  const post = () => { let x = prim(); while (tk[i] === '!') { i++; x = Number(falling(nat(x), x)); } return x; };
  const pow = () => { const b = post(); if (tk[i] === '^') { i++; return b ** una(); } return b; };
  const una = () => { if (tk[i] === '−') { i++; return -una(); } return pow(); };
  const term = () => { let x = una(); for (;;) { const t = tk[i]; if (t === '×') { i++; x *= una(); } else if (t === '÷') { i++; const y = una(); need(y !== 0, 'Divisão por zero'); x /= y; } else if (t && (N(t) || t === '(' || t === 'π' || t === 'e' || FN[t])) x *= pow(); else return x; } };
  const ex = () => { let x = term(); while (tk[i] === '+' || tk[i] === '−') x = tk[i++] === '+' ? x + term() : x - term(); return x; };
  const v = ex(); need(i >= tk.length, 'Confira a expressão'); need(isFinite(v), 'Resultado grande demais'); return v;
};
const frac = (x) => { let a = Math.abs(x), h = [0, 1], k = [1, 0]; for (let i = 0; i < 20; i++) { const q = Math.floor(a); h = [h[1], q * h[1] + h[0]]; k = [k[1], q * k[1] + k[0]]; if (k[1] > 1e5) return null; if (Math.abs(h[1] / k[1] - Math.abs(x)) < 1e-13 * Math.max(1, Math.abs(x))) return k[1] === 1 ? null : (x < 0 ? '−' : '') + h[1] + '/' + k[1]; a = 1 / (a - q); } return null; };
const nums = (t) => t.replace(/,(?=\s)/g, ' ').split(/[\s;]+/).filter(Boolean).map((x) => Number(x.replace('−', '-').replace(',', '.')));
const list = (t) => { const x = nums(t); need(x.every(isFinite), 'Há um valor que não é número na lista'); return x; };
const pairs = (t) => t.split('\n').filter((l) => l.trim()).map((l) => { const p = nums(l); need(p.length === 2 && p.every(isFinite), 'Cada linha precisa de dois números'); return p; });
const S = (t, m) => ({ t, m }), K = (k, v) => ({ k, v });
const n01 = (x, nm) => { need(x >= 0 && x <= 1, nm + ' precisa estar entre 0 e 1'); return x; };

const M = {
  prob: { title: 'Probabilidade', sub: '15 distribuições, com quantil', fn: Object.keys(D).map((k) => [k, D[k].s, D[k].label]),
    slots: (s, k) => [...D[k].par.map((l, i) => [k + i, l]), ...(s.inv ? [['q', 'P']] : s.op === 'in' ? [['a', 'a'], ['b', 'b']] : [['a', 'a']])],
    calc: (s, k, g) => {
      const d = D[k], p = d.par.map((_, i) => g(k + i)), ok = d.ok(p); need(ok === true, ok);
      const law = 'X ~ ' + d.s + '(' + (k === 'N' ? f(p[0]) + '; ' + (p[1] === 1 ? '1' : f(p[1]) + '²') : p.map((x) => f(x)).join('; ')) + ')', mom = d.mom(p), out = { steps: [] }, st = out.steps;
      let a, b, op = s.op;
      if (s.inv) { const q = g('q'); need(q > 0 && q < 1, 'P precisa estar entre 0 e 1'); a = quant(d, p, q, op === '<='); out.line = 'P(X ' + SIGN[op] + ' x) = ' + f(q) + ', ' + law; out.num = a; out.result = f(a); }
      else { a = g('a'); if (op === 'in') { b = g('b'); need(a <= b, 'a precisa ser menor ou igual a b'); } }
      let v, hit; const F = k === 'N' ? 'Φ' : 'F';
      if (d.disc) {
        const mn = d.min(p), tp = d.top(p), lo = Math.max(mn, op === '>' ? Math.floor(a) + 1 : op === '>=' || op === 'in' ? Math.ceil(a) : mn), hi = Math.min(tp, op === '<' ? Math.ceil(a) - 1 : op === '<=' ? Math.floor(a) : op === 'in' ? Math.floor(b) : tp);
        v = 0; const te = []; for (let j = lo; j <= hi; j++) { const y = d.pdf(j, p); v += y; if (te.length < 4) te.push(f(y, 4)); } v = Math.min(1, v); hit = [[lo, hi]];
        const c = hi - lo + 1;
        if (s.inv) st.push(S('Some as probabilidades desde o menor valor', 'F(k) = P(X ≤ k)'), S('Pare no primeiro k que atende', 'P(X ' + SIGN[op] + ' ' + a + ') = ' + pr(v)));
        else if (c < 1) st.push(S('Veja quais valores contam', 'Nenhum valor possível de X atende'));
        else st.push(S('Veja quais valores contam', 'X = ' + (op[0] === '>' && d.inf ? lo + ', ' + (lo + 1) + ', …' : c > 4 ? lo + ', …, ' + hi : Array.from({ length: c }, (_, i) => lo + i).join(', '))), S('Calcule cada um', 'P(X = k) = ' + d.form(p)), S('Some', te.join(' + ') + (c > 4 ? ' + …' : '') + ' = ' + pr(v)));
      } else {
        const A = d.tails(a, p), B = op === 'in' ? d.tails(b, p) : null; v = Math.max(0, op === 'in' ? (A[0] > 0.5 ? A[1] - B[1] : B[0] - A[0]) : op[0] === '<' ? A[0] : A[1]);
        hit = [op === 'in' ? [a, b] : op[0] === '<' ? [-Infinity, a] : [a, Infinity]];
        const z = (x) => (x - p[0]) / p[1];
        if (s.inv) { const q = g('q'), l = op === '<=' ? q : 1 - q; if (op === '>') st.push(S('Passe para a cauda esquerda', '1 − ' + f(q) + ' = ' + f(l))); st.push(S('Inverta a acumulada', (k === 'N' ? 'z = ' : 'x = ') + F + '⁻¹(' + f(l) + ') = ' + f(k === 'N' ? z(a) : a))); if (k === 'N') st.push(S('Desfaça a padronização', 'x = ' + f(p[0]) + ' + ' + f(z(a)) + ' · ' + f(p[1]) + ' = ' + f(a))); }
        else {
          let x = f(a), y = B && f(b);
          if (k === 'N') { x = f(z(a)); y = B && f(z(b)); const w = (u, r) => 'z = (' + f(u) + ' − ' + f(p[0]) + ') / ' + f(p[1]) + ' = ' + r; st.push(S('Padronize', w(a, x) + (B ? ' e ' + w(b, y) : ''))); } else st.push(S('Use a acumulada', 'F(x) = P(X ≤ x), com ' + law));
          if (B) st.push(S('Subtraia as acumuladas', F + '(' + y + ') − ' + F + '(' + x + ') = ' + pr(B[0]) + ' − ' + pr(A[0]) + ' = ' + pr(v)));
          else if (op[0] === '>') st.push(S('Use o complemento', '1 − ' + F + '(' + x + ') = 1 − ' + pr(A[0]) + ' = ' + pr(v))); else st.push(S('Leia a acumulada', F + '(' + x + ') = ' + pr(v)));
        }
      }
      if (!s.inv) { out.line = (op === 'in' ? 'P(' + f(a) + ' ≤ X ≤ ' + f(b) + ')' : 'P(X ' + SIGN[op] + ' ' + f(a) + ')') + ', ' + law; out.num = v; out.result = pr(v); }
      out.facts = [K(s.inv ? 'Probabilidade obtida' : 'Complemento', pr(s.inv ? v : Math.max(0, 1 - v))), K('Média E(X)', isNaN(mom[0]) ? 'não existe' : f(mom[0])), K('Desvio de X', isNaN(mom[1]) ? 'não existe' : f(mom[1])), K('Variância de X', isNaN(mom[1]) ? 'não existe' : f(mom[1] ** 2))];
      out.plot = plotD(d, p, hit); return out;
    } },
  ev: { title: 'Eventos', sub: 'União, condicional, Bayes', fn: [['un', 'A∪B', 'União'], ['cond', 'P(A|B)', 'Condicional'], ['inter', 'A∩B', 'Interseção'], ['tot', 'Total', 'Probabilidade total'], ['bay', 'Bayes', 'Teorema de Bayes'], ['comp', 'Aᶜ', 'Complementar'], ['dif', 'A−B', 'Diferença'], ['ind', 'Indep.', 'Teste de independência'], ['um', '≥ 1', 'Pelo menos um sucesso'], ['odds', 'Chance', 'Chance (odds)']],
    slots: (s, k) => ({ un: ['pA', 'pB', 'pAB'], cond: ['pAB', 'pB'], inter: ['pAdB', 'pB'], tot: ['pA', 'pBA', 'pBn'], bay: ['pA', 'pBA', 'pBn'], comp: ['pA'], dif: ['pA', 'pAB'], ind: ['pA', 'pB', 'pAB'], um: ['pA', 'evn'], odds: ['pA'] })[k].map((x) => [x, { pA: k === 'um' ? 'p' : 'P(A)', pB: 'P(B)', pAB: 'P(A∩B)', pAdB: 'P(A|B)', pBA: 'P(B|A)', pBn: 'P(B|Aᶜ)', evn: 'n' }[x]]),
    calc: (s, k, g) => {
      const P = (x) => n01(g(x), 'Cada probabilidade'), R = (line, v, steps, facts) => ({ line, num: v, result: pr(v), steps, facts: facts || [] });
      if (k === 'un') { const a = P('pA'), b = P('pB'), i = P('pAB'); need(i <= Math.min(a, b) + 1e-12, 'P(A∩B) não pode passar de P(A) nem de P(B)'); const v = a + b - i; need(v <= 1 + 1e-12, 'A união passaria de 1: confira os valores'); return R('P(A ∪ B)', v, [S('Some e tire a parte contada duas vezes', 'P(A) + P(B) − P(A∩B)'), S('Substitua', f(a) + ' + ' + f(b) + ' − ' + f(i) + ' = ' + f(v))], [K('Nenhum dos dois', f(1 - v)), K('Exatamente um', f(a + b - 2 * i))]); }
      if (k === 'cond') { const i = P('pAB'), b = P('pB'); need(b > 0, 'P(B) precisa ser maior que zero'); need(i <= b, 'P(A∩B) não pode passar de P(B)'); return R('P(A | B)', i / b, [S('Restrinja o espaço a B', 'P(A∩B) / P(B)'), S('Substitua', f(i) + ' / ' + f(b) + ' = ' + f(i / b))]); }
      if (k === 'inter') { const c = P('pAdB'), b = P('pB'); return R('P(A ∩ B)', c * b, [S('Use a regra do produto', 'P(A|B) · P(B)'), S('Substitua', f(c) + ' · ' + f(b) + ' = ' + f(c * b))]); }
      if (k === 'tot' || k === 'bay') { const a = P('pA'), c = P('pBA'), n = P('pBn'), t = a * c + (1 - a) * n, st = [S('Ache P(B) pela probabilidade total', f(a) + ' · ' + f(c) + ' + ' + f(1 - a) + ' · ' + f(n) + ' = ' + f(t))]; if (k === 'tot') return R('P(B)', t, st); need(t > 0, 'P(B) deu zero'); const v = a * c / t; return R('P(A | B)', v, [...st, S('Divida a parte que vem de A', f(a * c) + ' / ' + f(t) + ' = ' + f(v))], [K('P(B)', f(t)), K('P(Aᶜ | B)', f(1 - v)), K('P(A) antes de saber B', f(a))]); }
      const a = P('pA');
      if (k === 'comp') return R('P(Aᶜ)', 1 - a, [S('Tire do total', '1 − ' + f(a) + ' = ' + f(1 - a))]);
      if (k === 'dif') { const i = P('pAB'); need(i <= a, 'P(A∩B) não pode passar de P(A)'); return R('P(A − B)', a - i, [S('Tire de A o que também está em B', f(a) + ' − ' + f(i) + ' = ' + f(a - i))]); }
      if (k === 'ind') { const b = P('pB'), i = P('pAB'), e = Math.abs(a * b - i) < 1e-9; return { line: 'A e B são independentes?', num: a * b, result: e ? 'Sim' : 'Não', steps: [S('Multiplique as marginais', f(a) + ' · ' + f(b) + ' = ' + f(a * b)), S('Compare com P(A∩B)', f(a * b) + (e ? ' = ' : ' ≠ ') + f(i))], facts: [] }; }
      if (k === 'um') { const n = g('evn'); need(int(n) && n > 0, 'n precisa ser inteiro positivo'); const v = -Math.expm1(n * Math.log1p(-a)); return R('P(pelo menos 1 em ' + n + ')', v, [S('Ache a chance de nenhum', '(1 − ' + f(a) + ')^' + n + ' = ' + f(1 - v)), S('Use o complemento', '1 − ' + f(1 - v) + ' = ' + f(v))]); }
      need(a < 1, 'P(A) precisa ser menor que 1'); const v = a / (1 - a); return { line: 'Chance de A', num: v, result: f(v), steps: [S('Divida ocorrer por não ocorrer', f(a) + ' / ' + f(1 - a) + ' = ' + f(v))], facts: [K('Log da chance', a > 0 ? f(Math.log(v)) : '−∞')] };
    } },
  va: { title: 'Variável aleatória', sub: 'Tabela de x e P(x)', list: 'rv', ph: 'x e P(x) em cada linha', fn: [['E', 'E(X)', 'Esperança'], ['E2', 'E(X²)', 'Segundo momento'], ['V', 'Var(X)', 'Variância'], ['DP', 'DP(X)', 'Desvio padrão'], ['H', 'H(X)', 'Entropia em bits']], slots: () => [['rx', 'novo x'], ['rp', 'P(x)']], add: ['rx', 'rp'],
    calc: (s, k) => {
      const t = pairs(s.rv); need(t.length, 'Inclua valores de x e P(x)'); need(t.every((r) => r[1] >= 0), 'P(x) não pode ser negativa'); const tot = sum(t.map((r) => r[1])); need(Math.abs(tot - 1) < 1e-6, 'As P(x) somam ' + f(tot) + ', e precisam somar 1');
      const E = sum(t.map((r) => r[0] * r[1])), E2 = sum(t.map((r) => r[0] ** 2 * r[1])), V = Math.max(0, E2 - E * E), H = -sum(t.map((r) => r[1] ? r[1] * Math.log2(r[1]) : 0)), v = { E, E2, V, DP: Math.sqrt(V), H }[k];
      const prod = (e) => t.slice(0, 4).map((r) => (r[0] < 0 ? '(' + f(r[0]) + ')' : f(r[0])) + e + ' · ' + f(r[1])).join(' + ') + (t.length > 4 ? ' + …' : '');
      const st = k === 'H' ? [S('Some −P(x) · log₂ P(x)', f(H) + ' bits')] : [...(k !== 'E2' ? [S('Some x · P(x)', prod('') + ' = ' + f(E))] : []), ...(k !== 'E' ? [S('Some x² · P(x)', prod('²') + ' = ' + f(E2))] : []), ...(k === 'V' || k === 'DP' ? [S('Subtraia E(X)²', f(E2) + ' − ' + f(E) + '² = ' + f(V))] : []), ...(k === 'DP' ? [S('Tire a raiz', '√' + f(V) + ' = ' + f(v))] : [])];
      const xs = t.map((r) => r[0]), x0 = Math.min(...xs), x1 = Math.max(...xs), W = (x1 - x0) || 1, X = (x) => 40 + (x - x0) / W * 920, mx = Math.max(...t.map((r) => r[1]));
      return { line: { E: 'E(X)', E2: 'E(X²)', V: 'Var(X)', DP: 'DP(X)', H: 'H(X)' }[k], num: v, result: f(v), steps: st, facts: [K('E(X)', f(E)), K('Var(X)', f(V)), K('DP(X)', f(Math.sqrt(V)))], plot: { rest: t.map((r) => 'M' + (X(r[0]) - 18) + ' 339V' + (339 - r[1] / mx * 315) + 'h36V339Z').join(''), mark: 'M' + X(E) + ' 10V339', ticks: ticksOf(x0, x0 + W, X) } };
    } },
  cont: { title: 'Contagem', sub: 'Fatorial, combinação, arranjo', fn: [['fat', 'n!', 'Fatorial'], ['arr', 'A(n,k)', 'Arranjo'], ['comb', 'C(n,k)', 'Combinação'], ['rep', 'CR(n,k)', 'Combinação com repetição'], ['pot', 'nᵏ', 'Arranjo com repetição'], ['circ', 'Circ.', 'Permutação circular'], ['pr', 'n!/a!b!', 'Permutação com repetição'], ['des', '!n', 'Desarranjo'], ['sti', 'S(n,k)', 'Stirling de 2ª espécie'], ['cat', 'Catalan', 'Número de Catalan']],
    slots: (s, k) => ({ fat: ['n'], circ: ['n'], des: ['n'], cat: ['n'], pr: ['r1', 'r2', 'r3'] }[k] || ['n', 'k']).map((x) => [x, { r1: 'repete a', r2: 'repete b', r3: 'repete c' }[x] || x]),
    calc: (s, k, g) => {
      const N = (x) => { const v = g(x); need(int(v) && v >= 0 && v <= 1000, 'Use inteiros de 0 a 1000'); return v; }, seq = (a, m) => m === 0 ? '1' : m <= 6 ? Array.from({ length: m }, (_, i) => a - i).join(' · ') : [a, a - 1, a - 2, '…', a - m + 1].join(' · ');
      const st = []; let v, line;
      if (k === 'pr') { const r = ['r1', 'r2', 'r3'].map(N), n = sum(r); need(n <= 1000, 'O total pode ir até 1000'); v = falling(n, n) / r.reduce((a, x) => a * falling(x, x), 1n); line = n + '! / (' + r.map((x) => x + '!').join(' · ') + ')'; st.push(S('Some as repetições', r.join(' + ') + ' = ' + n), S('Divida pelas trocas entre iguais', line)); }
      else {
        const n = N('n');
        if (k === 'fat') { v = falling(n, n); line = n + '!'; st.push(S('Multiplique de n até 1', n ? seq(n, n) : '0! = 1 por definição')); }
        else if (k === 'circ') { need(n > 0, 'n precisa ser pelo menos 1'); v = falling(n - 1, n - 1); line = '(' + n + ' − 1)!'; st.push(S('Fixe um elemento e permute o resto', (n - 1) + '!')); }
        else if (k === 'des') { let a = 1n, b = 0n; v = n === 0 ? 1n : 0n; for (let i = 2; i <= n; i++) { v = BigInt(i - 1) * (a + b); a = b; b = v; } line = '!' + n; st.push(S('Conte as trocas sem ninguém no próprio lugar', '!n = (n − 1) · (!(n−1) + !(n−2))')); }
        else if (k === 'cat') { v = comb(2 * n, n) / BigInt(n + 1); line = 'Cat(' + n + ')'; st.push(S('Use a fórmula', 'C(2n; n) / (n + 1) = C(' + 2 * n + '; ' + n + ') / ' + (n + 1))); }
        else {
          const j = N('k');
          if (k === 'pot') { v = BigInt(n) ** BigInt(j); line = n + '^' + j; st.push(S('A ordem importa e pode repetir', 'nᵏ = ' + line)); }
          else if (k === 'sti') { need(n <= 200, 'Aqui n pode ir até 200'); let r = [1n]; for (let i = 1; i <= n; i++) r = Array.from({ length: i + 1 }, (_, m) => (m ? r[m - 1] : 0n) + BigInt(m) * (r[m] || 0n)); v = r[j] || 0n; line = 'S(' + n + '; ' + j + ')'; st.push(S('Conte as partições em k grupos não vazios', 'S(n; k) = k · S(n−1; k) + S(n−1; k−1)')); }
          else {
            need(k !== 'rep' || n > 0, 'n precisa ser pelo menos 1'); const top = k === 'rep' ? n + j - 1 : n; v = k === 'arr' ? (j > n ? 0n : falling(n, j)) : comb(top, j); line = { arr: 'A', comb: 'C', rep: 'CR' }[k] + '(' + n + '; ' + j + ')';
            st.push(S({ arr: 'A ordem importa e não repete', comb: 'A ordem não importa e não repete', rep: 'A ordem não importa e pode repetir' }[k], { arr: 'n! / (n − k)!', comb: 'n! / (k! · (n − k)!)', rep: 'C(n + k − 1; k) = C(' + top + '; ' + j + ')' }[k]));
            st.push(j > top ? S('Compare k com n', 'k é maior que n: não há como escolher') : S('Cancele os fatores repetidos', k === 'arr' ? seq(n, j) : '(' + seq(top, j) + ') / ' + j + '!'));
          }
        }
      }
      const d = v.toString(); st.push(S('Resultado exato', d.length <= 320 ? v.toLocaleString('pt-BR') : 'Número com ' + d.length + ' dígitos'));
      return { line, num: Number(v), result: big(v), steps: st, facts: [] };
    } },
  expr: { title: 'Expressão', sub: 'Conta livre com + − × ÷ e funções', fn: ['+', '−', '×', '÷', '^', '(', ')', ';', '!', '√(', 'C(', 'A(', 'CR(', 'Φ(', 'ln(', 'exp(', 'π', 'e', 'Ans'].map((x) => [x, /^(C|A|CR)\($/.test(x) ? x + 'n;k)' : x.replace(/(.)\($/, '$1'), { '√(': 'Raiz', 'Φ(': 'Acumulada da normal padrão', 'C(': 'Combinação', 'A(': 'Arranjo', 'CR(': 'Combinação com repetição', 'Ans': 'Último resultado guardado', '÷': 'Dividir', '×': 'Vezes', '^': 'Potência', '!': 'Fatorial', ';': 'Separador' }[x] || x]), slots: () => [['ex', 'expressão']],
    calc: (s) => { const src = s.v.ex ?? 'C(5;2)×C(4;1)÷C(9;3)'; need(src, 'Digite uma expressão'); const v = evalx(src.replace(/Ans/g, '(' + String(s.ans || 0).replace(/e([+-]?\d+)/, '×10^$1').replace(/\+/g, '').replace(/-/g, '−').replace('.', ',') + ')')), fr = frac(v); return { line: '=', num: v, result: f(v, 10), steps: [], facts: [...(fr ? [K('Como fração', fr)] : []), K('Em porcentagem', f(v * 100, 6) + '%')] }; } },
  dad: { title: 'Dados', sub: 'Média, desvio, quartis, forma', list: 'data', ph: 'Valores separados por espaço ou linha', fn: [['m', 'x̄', 'Média'], ['med', 'Med', 'Mediana'], ['mo', 'Moda', 'Moda'], ['s', 's', 'Desvio amostral'], ['s2', 's²', 'Variância amostral'], ['q1', 'Q₁', 'Primeiro quartil'], ['q3', 'Q₃', 'Terceiro quartil'], ['iq', 'AIQ', 'Amplitude interquartil'], ['cv', 'CV', 'Coeficiente de variação'], ['ep', 'EP', 'Erro padrão'], ['sp', 'σ', 'Desvio populacional'], ['mg', 'MG', 'Média geométrica'], ['mh', 'MH', 'Média harmônica'], ['as', 'Assim.', 'Assimetria'], ['cu', 'Curt.', 'Curtose']].map((r) => r[0] === 'm' ? ['m', 'Média', 'Média'] : r), slots: () => [['nv', 'novo valor']], add: ['nv'],
    calc: (s, k) => {
      const x = list(s.data).sort((a, b) => a - b), n = x.length; need(n > 1, 'Inclua pelo menos dois valores'); const T1 = sum(x), m = T1 / n, ss = sum(x.map((a) => (a - m) ** 2)), v2 = ss / (n - 1), sd = Math.sqrt(v2), mk = (j) => sum(x.map((a) => (a - m) ** j)) / n, q = (p) => { const h = (n - 1) * p, i = Math.floor(h); return x[i] + (h - i) * ((x[i + 1] ?? x[i]) - x[i]); }, Q1 = q(0.25), Q3 = q(0.75);
      const cnt = {}; x.forEach((a) => { cnt[a] = (cnt[a] || 0) + 1; }); const mc = Math.max(...Object.values(cnt)), mo = Object.keys(cnt).filter((a) => cnt[a] === mc).map(Number).sort((a, b) => a - b);
      const p0 = S('Ache a média', f(T1) + ' / ' + n + ' = ' + f(m)), p1 = S('Some os quadrados dos desvios', 'Σ(xᵢ − média)² = ' + f(ss)), p2 = S('Divida por n − 1', f(ss) + ' / ' + (n - 1) + ' = ' + f(v2)), p3 = S('Tire a raiz', '√' + f(v2) + ' = ' + f(sd));
      const R = { m: () => [m, [p0]], med: () => [q(0.5), [S('Ordene e pegue o centro', n % 2 ? 'posição ' + (n + 1) / 2 : 'média das posições ' + n / 2 + ' e ' + (n / 2 + 1))]], mo: () => [mo[0], [S('Conte as repetições', mc === 1 ? 'nenhum valor se repete' : mo.map((a) => f(a)).join('; ') + ' aparece(m) ' + mc + ' vezes')], mc === 1 ? 'não há' : mo.slice(0, 3).map((a) => f(a, 5)).join('; ')], s: () => [sd, [p0, p1, p2, p3]], s2: () => [v2, [p0, p1, p2]], q1: () => [Q1, [S('Interpole na posição', '(n − 1) · 0,25 + 1 = ' + f((n - 1) * 0.25 + 1))]], q3: () => [Q3, [S('Interpole na posição', '(n − 1) · 0,75 + 1 = ' + f((n - 1) * 0.75 + 1))]], iq: () => [Q3 - Q1, [S('Subtraia os quartis', f(Q3) + ' − ' + f(Q1) + ' = ' + f(Q3 - Q1))]], cv: () => { need(m !== 0, 'O CV não existe com média zero'); return [sd / Math.abs(m), [S('Divida o desvio pela média', f(sd) + ' / ' + f(Math.abs(m)) + ' = ' + f(sd / Math.abs(m)))], f(sd / Math.abs(m) * 100, 5) + '%']; }, ep: () => [sd / Math.sqrt(n), [S('Divida o desvio por √n', f(sd) + ' / √' + n + ' = ' + f(sd / Math.sqrt(n)))]], sp: () => [Math.sqrt(ss / n), [p0, p1, S('Divida por n e tire a raiz', '√(' + f(ss) + ' / ' + n + ') = ' + f(Math.sqrt(ss / n)))]], mg: () => { need(x[0] > 0, 'A média geométrica pede valores positivos'); const l = sum(x.map(Math.log)) / n; return [Math.exp(l), [S('Tire a média dos logaritmos', f(l)), S('Volte com a exponencial', 'e^' + f(l) + ' = ' + f(Math.exp(l)))]]; }, mh: () => { need(x[0] > 0, 'A média harmônica pede valores positivos'); const h = sum(x.map((a) => 1 / a)); return [n / h, [S('Divida n pela soma dos inversos', n + ' / ' + f(h) + ' = ' + f(n / h))]]; }, as: () => { need(ss > 0, 'Todos os valores são iguais'); const g = mk(3) / mk(2) ** 1.5; return [g, [S('Divida o 3º momento por σ³', f(mk(3)) + ' / ' + f(mk(2) ** 1.5) + ' = ' + f(g))]]; }, cu: () => { need(ss > 0, 'Todos os valores são iguais'); const g = mk(4) / mk(2) ** 2 - 3; return [g, [S('Divida o 4º momento por σ⁴ e tire 3', f(mk(4)) + ' / ' + f(mk(2) ** 2) + ' − 3 = ' + f(g)), S('Leia', g > 0 ? 'Caudas mais pesadas que as da normal' : 'Caudas mais leves que as da normal')]]; } }[k]();
      const b = Math.min(20, Math.ceil(Math.log2(n)) + 1), W = (x[n - 1] - x[0]) || 1, h = Array(b).fill(0); x.forEach((a) => h[Math.min(b - 1, Math.floor((a - x[0]) / W * b))]++); const mx = Math.max(...h), w = 1000 / b, X = (a) => (a - x[0]) / W * 1000, out = x.filter((a) => a < Q1 - 1.5 * (Q3 - Q1) || a > Q3 + 1.5 * (Q3 - Q1));
      return { line: { m: 'Média', med: 'Mediana', mo: 'Moda', s: 'Desvio padrão amostral', s2: 'Variância amostral', q1: '1º quartil', q3: '3º quartil', iq: 'Amplitude interquartil', cv: 'Coeficiente de variação', ep: 'Erro padrão da média', sp: 'Desvio padrão populacional', mg: 'Média geométrica', mh: 'Média harmônica', as: 'Assimetria', cu: 'Excesso de curtose' }[k] + ' de ' + n + ' valores', num: R[0], result: R[2] || f(R[0]), steps: R[1], facts: [K('Soma', f(T1)), K('Média', f(m)), K('Mediana', f(q(0.5))), K('Desvio amostral', f(sd)), K('Mínimo e máximo', f(x[0]) + ' e ' + f(x[n - 1])), K('Valores atípicos', out.length ? out.slice(0, 4).map((a) => f(a, 5)).join('; ') + (out.length > 4 ? '; …' : '') : 'nenhum')], plot: { rest: h.map((c, i) => c ? 'M' + (i * w + 3) + ' 339V' + (339 - c / mx * 315) + 'H' + ((i + 1) * w - 3) + 'V339Z' : '').join(''), mark: 'M' + X(m) + ' 4V339', ticks: ticksOf(x[0], x[0] + W, X) } };
    } },
  reg: { title: 'Regressão e correlação', sub: 'Pares x e y', list: 'xy', ph: 'x e y em cada linha', fn: [['r', 'r', 'Correlação de Pearson'], ['b1', 'b₁', 'Inclinação'], ['b0', 'b₀', 'Intercepto'], ['r2', 'R²', 'Coeficiente de determinação'], ['yh', 'ŷ', 'Previsão'], ['cov', 'Cov', 'Covariância'], ['rs', 'ρ', 'Correlação de Spearman'], ['se', 'sₑ', 'Erro padrão residual'], ['tb', 't', 'Estatística t da inclinação'], ['pb', 'p-valor', 'p-valor da inclinação']].map((r) => r[0] === 'yh' ? ['yh', 'Prever', 'Previsão'] : r), slots: (s, k) => [['x', 'novo x'], ['y', 'novo y'], ...(k === 'yh' ? [['x0', 'prever em x']] : [])], add: ['x', 'y'],
    calc: (s, k, g) => {
      const t = pairs(s.xy), n = t.length; need(n > 2, 'Inclua pelo menos três pares'); const x = t.map((r) => r[0]), y = t.map((r) => r[1]), mx = sum(x) / n, my = sum(y) / n, c = (u, v, a, b) => sum(u.map((q, i) => (q - a) * (v[i] - b))), sx = c(x, x, mx, mx), sy = c(y, y, my, my), xy = c(x, y, mx, my); need(sx > 0 && sy > 0, 'x e y precisam variar');
      const b1 = xy / sx, b0 = my - b1 * mx, r = xy / Math.sqrt(sx * sy), sse = Math.max(0, sy - b1 * xy), se = Math.sqrt(sse / (n - 2)), tb = b1 / (se / Math.sqrt(sx)), pb = isFinite(tb) ? 2 * D.t.tails(Math.abs(tb), [n - 2])[1] : 0, rk = (u) => u.map((a) => (u.filter((b) => b < a).length + u.filter((b) => b <= a).length + 1) / 2), rx = rk(x), ry = rk(y), mr = (n + 1) / 2, rs = c(rx, ry, mr, mr) / Math.sqrt(c(rx, rx, mr, mr) * c(ry, ry, mr, mr));
      const eq = 'ŷ = ' + f(b0, 5) + (b1 < 0 ? ' − ' : ' + ') + f(Math.abs(b1), 5) + 'x', B1 = S('Ache a inclinação', 'Sxy / Sxx = ' + f(xy) + ' / ' + f(sx) + ' = ' + f(b1)), B0 = S('Ache o intercepto', f(my) + ' − ' + f(b1) + ' · ' + f(mx) + ' = ' + f(b0)), Rr = S('Divida Sxy pela raiz de Sxx · Syy', f(xy) + ' / √(' + f(sx) + ' · ' + f(sy) + ') = ' + f(r));
      let x0 = 0; if (k === 'yh') x0 = g('x0');
      const R = { r: [r, [Rr]], b1: [b1, [B1]], b0: [b0, [B1, B0]], r2: [r * r, [Rr, S('Eleve ao quadrado', f(r * r))]], yh: [b0 + b1 * x0, [B1, B0, S('Substitua x', f(b0) + ' + ' + f(b1) + ' · ' + f(x0) + ' = ' + f(b0 + b1 * x0))]], cov: [xy / (n - 1), [S('Divida Sxy por n − 1', f(xy) + ' / ' + (n - 1) + ' = ' + f(xy / (n - 1)))]], rs: [rs, [S('Troque os valores por postos', 'empates recebem o posto médio'), S('Correlacione os postos', f(rs))]], se: [se, [S('Raiz do erro médio com n − 2 graus', '√(' + f(sse) + ' / ' + (n - 2) + ') = ' + f(se))]], tb: [tb, [B1, S('Divida pelo erro padrão', f(b1) + ' / ' + f(se / Math.sqrt(sx)) + ' = ' + f(tb))]], pb: [pb, [S('Calcule t', f(tb)), S('Some as duas caudas', 'com ' + (n - 2) + ' graus de liberdade: ' + f(pb))]] }[k];
      const x1 = Math.min(...x), x2 = Math.max(...x), Y = [...y, b0 + b1 * x1, b0 + b1 * x2], y1 = Math.min(...Y), y2 = Math.max(...Y), X = (a) => 20 + (a - x1) / (x2 - x1) * 960, Z = (a) => 325 - (a - y1) / (y2 - y1) * 305;
      return { line: k === 'yh' ? 'ŷ em x = ' + f(x0) : { r: 'Correlação r', b1: 'Inclinação b₁', b0: 'Intercepto b₀', r2: 'R²', cov: 'Covariância amostral', rs: 'Spearman ρ', se: 'Erro padrão residual', tb: 't da inclinação', pb: 'p-valor bilateral da inclinação' }[k] + ', ' + n + ' pares', num: R[0], result: f(R[0]), steps: R[1], facts: [K('Reta', eq), K('r', f(r)), K('R²', f(r * r)), K('p-valor da inclinação', f(pb, 4))], plot: { dots: t.map((q) => 'M' + X(q[0]).toFixed(1) + ' ' + Z(q[1]).toFixed(1) + 'h0.01').join(''), mark: 'M' + X(x1) + ' ' + Z(b0 + b1 * x1) + 'L' + X(x2) + ' ' + Z(b0 + b1 * x2), ticks: ticksOf(x1, x2, X) } };
    } },
  inf: { title: 'Inferência', sub: 'Intervalos, testes, tamanho de amostra', fn: [['im', 'IC μ', 'Intervalo para a média'], ['ip', 'IC p', 'Intervalo para a proporção'], ['iv', 'IC σ²', 'Intervalo para a variância'], ['idm', 'IC Δμ', 'Intervalo para diferença de médias'], ['idp', 'IC Δp', 'Intervalo para diferença de proporções'], ['tm', 'H₀ μ', 'Teste para a média'], ['tp', 'H₀ p', 'Teste para a proporção'], ['tv', 'H₀ σ²', 'Teste para a variância'], ['t2', 'H₀ Δμ', 'Teste para duas médias (Welch)'], ['tp2', 'H₀ Δp', 'Teste para duas proporções'], ['tf', 'H₀ F', 'Teste para duas variâncias'], ['nm', 'n μ', 'Amostra para estimar média'], ['np', 'n p', 'Amostra para estimar proporção'], ['pw', 'Poder', 'Poder do teste z para a média'], ['dc', 'd', 'Tamanho de efeito d de Cohen']],
    slots: (s, k) => ({ im: 'xb sd n cf', ip: 'k n cf', iv: 'sd n cf', idm: 'xb sd n xb2 sd2 n2 cf', idp: 'k n k2 n2 cf', tm: 'xb sd n m0', tp: 'k n p0', tv: 'sd n s0', t2: 'xb sd n xb2 sd2 n2', tp2: 'k n k2 n2', tf: 'sd n sd2 n2', nm: 'sd er cf', np: 'pp ep cf', pw: 'de sd n al', dc: 'xb sd n xb2 sd2 n2' })[k].split(' ').map((x) => ['i_' + x, { xb: /2|d[mc]/.test(k) ? 'média 1' : 'média', sd: k === 'nm' || k === 'pw' ? 'σ' : /t2|tf|d[mc]/.test(k) ? 's₁' : 's', n: /2|tf|id|dc/.test(k) ? 'n₁' : 'n', xb2: 'média 2', sd2: 's₂', n2: 'n₂', k: /2|id/.test(k) ? 'suc. 1' : 'sucessos', k2: 'suc. 2', cf: 'conf. %', m0: 'μ₀', p0: 'p₀', s0: 'σ₀', er: 'erro', ep: 'erro', pp: 'p prév.', de: 'difer.', al: 'α' }[x]]),
    calc: (s, k, G) => {
      const g = (x) => G('i_' + x), N = (x) => { const v = g(x); need(int(v) && v > 1, 'n precisa ser inteiro maior que 1'); return v; }, sp = (x) => { const v = g(x); need(v > 0, 'O desvio precisa ser maior que zero'); return v; }, conf = () => { const c = g('cf'); need(c > 0 && c < 100, 'A confiança vai de 0 a 100%'); return 1 - c / 100; }, suc = (x, n) => { const v = g(x); need(int(v) && v >= 0 && v <= n, 'Sucessos: inteiro de 0 até n'); return v; }, Z = (a) => quant(D.N, [0, 1], a / 2, false), pc = (a) => f(100 * (1 - a), 5) + '%';
      const IC = (lb, a, lo, hi, st, fx, pl) => ({ line: 'IC de ' + pc(a) + ' para ' + lb, num: hi, result: '[' + f(lo, 5) + '; ' + f(hi, 5) + ']', steps: [...st, S('Monte o intervalo', f(lo) + ' até ' + f(hi))], facts: fx || [], plot: pl });
      const mid = (d, p, c) => plotD(d, p, [[-c, c]]);
      const test = (h0, nm, stt, d, p, st) => { const [l, r] = d.tails(stt, p), pv = Math.min(1, 2 * Math.min(l, r)), sym = d === D.N || d === D.t; return { line: 'H₀: ' + h0 + '  (bilateral)', num: pv, result: 'p = ' + f(pv, 4), steps: [...st, S('Some as duas caudas', 'p = ' + f(pv))], facts: [K('Estatística ' + nm, f(stt)), ...(d === D.N ? [] : [K('Graus de liberdade', p.map((x) => f(x, 5)).join(' e '))]), K('p unilateral à esquerda', f(l, 5)), K('p unilateral à direita', f(r, 5)), K('Com α = 0,05', pv < 0.05 ? 'rejeita H₀' : 'não rejeita H₀')], plot: plotD(d, p, sym ? [[-Infinity, -Math.abs(stt)], [Math.abs(stt), Infinity]] : [l < r ? [-Infinity, stt] : [stt, Infinity]]) }; };
      const wel = () => { const x = g('xb'), a = sp('sd') ** 2, n = N('n'), y = g('xb2'), b = sp('sd2') ** 2, m = N('n2'), v = a / n + b / m; return { d: x - y, e: Math.sqrt(v), gl: v * v / ((a / n) ** 2 / (n - 1) + (b / m) ** 2 / (m - 1)), a, b, n, m }; };
      const p2 = () => { const n = N('n'), m = N('n2'), x = suc('k', n), y = suc('k2', m); return { n, m, a: x / n, b: y / m, c: (x + y) / (n + m) }; };
      if (k === 'im') { const x = g('xb'), sd = sp('sd'), n = N('n'), a = conf(), t = quant(D.t, [n - 1], a / 2, false), e = sd / Math.sqrt(n); return IC('μ', a, x - t * e, x + t * e, [S('Ache o erro padrão', f(sd) + ' / √' + n + ' = ' + f(e)), S('Ache o t crítico', 'com ' + (n - 1) + ' graus: ' + f(t)), S('Ache a margem', f(t) + ' · ' + f(e) + ' = ' + f(t * e))], [K('Margem de erro', f(t * e)), K('Erro padrão', f(e)), K('t crítico', f(t))], mid(D.t, [n - 1], t)); }
      if (k === 'ip') { const n = N('n'), q = suc('k', n) / n, a = conf(), z = Z(a), e = Math.sqrt(q * (1 - q) / n), z2 = z * z / n, c = (q + z2 / 2) / (1 + z2), w = z / (1 + z2) * Math.sqrt(q * (1 - q) / n + z2 / (4 * n)); return IC('p (Wilson)', a, Math.max(0, c - w), Math.min(1, c + w), [S('Ache a proporção', f(q)), S('Ache o z crítico', f(z)), S('Centro e margem de Wilson', f(c) + ' ± ' + f(w))], [K('Proporção observada', f(q)), K('Intervalo de Wald', '[' + f(q - z * e, 4) + '; ' + f(q + z * e, 4) + ']')], mid(D.N, [0, 1], z)); }
      if (k === 'iv') { const sd = sp('sd'), n = N('n'), a = conf(), c1 = quant(D.Q, [n - 1], a / 2, false), c2 = quant(D.Q, [n - 1], a / 2, true), q = (n - 1) * sd * sd; return IC('σ²', a, q / c1, q / c2, [S('Ache (n − 1) · s²', f(q)), S('Ache os χ² críticos', f(c2) + ' e ' + f(c1))], [K('Intervalo para σ', '[' + f(Math.sqrt(q / c1), 4) + '; ' + f(Math.sqrt(q / c2), 4) + ']')], plotD(D.Q, [n - 1], [[c2, c1]])); }
      if (k === 'idm') { const w = wel(), a = conf(), t = quant(D.t, [w.gl], a / 2, false); return IC('μ₁ − μ₂', a, w.d - t * w.e, w.d + t * w.e, [S('Ache a diferença', f(w.d)), S('Ache o erro padrão', '√(s₁²/n₁ + s₂²/n₂) = ' + f(w.e)), S('Ache o t crítico (Welch)', 'com ' + f(w.gl, 5) + ' graus: ' + f(t))], [K('Diferença', f(w.d)), K('Margem de erro', f(t * w.e))], mid(D.t, [w.gl], t)); }
      if (k === 'idp') { const q = p2(), a = conf(), z = Z(a), e = Math.sqrt(q.a * (1 - q.a) / q.n + q.b * (1 - q.b) / q.m), d = q.a - q.b; return IC('p₁ − p₂', a, d - z * e, d + z * e, [S('Ache as proporções', f(q.a) + ' e ' + f(q.b)), S('Ache o erro padrão', f(e)), S('Ache o z crítico', f(z))], [K('Diferença', f(d)), K('Margem de erro', f(z * e))], mid(D.N, [0, 1], z)); }
      if (k === 'tm') { const x = g('xb'), sd = sp('sd'), n = N('n'), m = g('m0'), e = sd / Math.sqrt(n), t = (x - m) / e; return test('μ = ' + f(m), 't', t, D.t, [n - 1], [S('Ache o erro padrão', f(sd) + ' / √' + n + ' = ' + f(e)), S('Calcule t', '(' + f(x) + ' − ' + f(m) + ') / ' + f(e) + ' = ' + f(t))]); }
      if (k === 'tp') { const n = N('n'), q = suc('k', n) / n, p = g('p0'); need(un(p), 'p₀ precisa estar entre 0 e 1'); const e = Math.sqrt(p * (1 - p) / n), z = (q - p) / e; return test('p = ' + f(p), 'z', z, D.N, [0, 1], [S('Ache a proporção', f(q)), S('Ache o erro padrão sob H₀', f(e)), S('Calcule z', '(' + f(q) + ' − ' + f(p) + ') / ' + f(e) + ' = ' + f(z))]); }
      if (k === 'tv') { const sd = sp('sd'), n = N('n'), o = sp('s0'), c = (n - 1) * sd * sd / (o * o); return test('σ = ' + f(o), 'χ²', c, D.Q, [n - 1], [S('Calcule χ²', '(n − 1) · s² / σ₀² = ' + f(c))]); }
      if (k === 't2') { const w = wel(); return test('μ₁ = μ₂', 't', w.d / w.e, D.t, [w.gl], [S('Ache o erro padrão', '√(s₁²/n₁ + s₂²/n₂) = ' + f(w.e)), S('Calcule t', f(w.d) + ' / ' + f(w.e) + ' = ' + f(w.d / w.e)), S('Ajuste os graus (Welch)', f(w.gl))]); }
      if (k === 'tp2') { const q = p2(), e = Math.sqrt(q.c * (1 - q.c) * (1 / q.n + 1 / q.m)); need(e > 0, 'As proporções não variam'); return test('p₁ = p₂', 'z', (q.a - q.b) / e, D.N, [0, 1], [S('Junte as amostras', 'p = ' + f(q.c)), S('Ache o erro padrão', f(e)), S('Calcule z', '(' + f(q.a) + ' − ' + f(q.b) + ') / ' + f(e) + ' = ' + f((q.a - q.b) / e))]); }
      if (k === 'tf') { const a = sp('sd'), n = N('n'), b = sp('sd2'), m = N('n2'), F = a * a / (b * b); return test('σ₁ = σ₂', 'F', F, D.F, [n - 1, m - 1], [S('Divida as variâncias', f(a * a) + ' / ' + f(b * b) + ' = ' + f(F))]); }
      const Nn = (a, z, v, how) => ({ line: 'n mínimo com ' + pc(a), num: Math.ceil(v - 1e-9), result: Math.ceil(v - 1e-9).toLocaleString('pt-BR'), steps: [S('Ache o z crítico', f(z)), S('Aplique a fórmula', how + ' = ' + f(v)), S('Arredonde para cima', String(Math.ceil(v - 1e-9)))], facts: [] });
      if (k === 'nm') { const o = sp('sd'), e = g('er'), a = conf(); need(e > 0, 'O erro precisa ser maior que zero'); const z = Z(a); return Nn(a, z, (z * o / e) ** 2, '(z · σ / E)²'); }
      if (k === 'np') { const p = g('pp'), e = g('ep'), a = conf(); need(un(p), 'p precisa estar entre 0 e 1'); need(e > 0 && e < 1, 'O erro precisa estar entre 0 e 1'); const z = Z(a); return Nn(a, z, z * z * p * (1 - p) / (e * e), 'z² · p · (1 − p) / E²'); }
      if (k === 'pw') { const d = g('de'), o = sp('sd'), n = N('n'), a = g('al'); need(un(a), 'α precisa estar entre 0 e 1'); const z = Z(a), c = d * Math.sqrt(n) / o, v = nt(z - c)[1] + nt(-z - c)[0]; return { line: 'Poder para detectar ' + f(d), num: v, result: f(v, 5), steps: [S('Ache o z crítico', f(z)), S('Ache o deslocamento', 'diferença · √n / σ = ' + f(c)), S('Some a área fora dos críticos', f(v))], facts: [K('Erro tipo II (β)', f(1 - v, 5))], plot: plotD(D.N, [c, 1], [[-Infinity, -z], [z, Infinity]]) }; }
      const w = wel(), sg = Math.sqrt(((w.n - 1) * w.a + (w.m - 1) * w.b) / (w.n + w.m - 2)), v = w.d / sg, av = Math.abs(v); return { line: 'd de Cohen', num: v, result: f(v), steps: [S('Junte os desvios', f(sg)), S('Divida a diferença', f(w.d) + ' / ' + f(sg) + ' = ' + f(v))], facts: [K('Leitura usual', av < 0.2 ? 'desprezível' : av < 0.5 ? 'pequeno' : av < 0.8 ? 'médio' : 'grande')] };
    } },
  mat: { title: 'Matrizes', sub: 'Álgebra, autovalores, χ², ANOVA, Markov', fn: [['add', 'A+B', 'Soma'], ['sub', 'A−B', 'Subtração'], ['mul', 'A·B', 'Produto'], ['inv', 'A⁻¹', 'Inversa'], ['tr', 'Aᵀ', 'Transposta'], ['det', 'det', 'Determinante'], ['rk', 'posto', 'Posto'], ['tc', 'traço', 'Traço'], ['eig', 'λ', 'Autovalores'], ['sol', 'AX=B', 'Sistema linear'], ['chi', 'χ²', 'Teste de independência'], ['ano', 'ANOVA', 'ANOVA: cada coluna é um grupo'], ['cov', 'Cov', 'Covariância: cada coluna é uma variável'], ['cor', 'Corr', 'Correlação: cada coluna é uma variável'], ['mk', 'π', 'Distribuição estacionária de Markov']],
    slots: (s) => { const [r, c] = s.dim[s.mat], o = []; for (let i = 0; i < r; i++) for (let j = 0; j < c; j++) o.push([s.mat + i + j, '']); return o; },
    calc: (s, k, g) => {
      const get = (m) => Array.from({ length: s.dim[m][0] }, (_, i) => Array.from({ length: s.dim[m][1] }, (_, j) => g(m + i + j))), sq = (A) => need(A.length === A[0].length, 'A precisa ser quadrada'), one = (line, v, steps, facts, plot) => ({ line, num: v, result: f(v), steps, facts: facts || [], plot }), mt = (line, R, steps, facts) => ({ line, rows: R, num: R[0][0], result: '', steps, facts: facts || [] });
      if (k === 'ano') {
        const [r, c] = s.dim.A, G = Array.from({ length: c }, (_, j) => Array.from({ length: r }, (_, i) => s.v['A' + i + j] === '' ? null : g('A' + i + j)).filter((x) => x !== null)), all = G.flat(), n = all.length; need(c > 1 && G.every((x) => x.length) && n > c, 'Use 2 ou mais colunas e mais valores que grupos');
        const m = sum(all) / n, me = G.map((x) => sum(x) / x.length), sb = sum(G.map((x, j) => x.length * (me[j] - m) ** 2)), sw = sum(G.map((x, j) => sum(x.map((y) => (y - me[j]) ** 2)))); need(sw > 0, 'Não há variação dentro dos grupos'); const F = sb / (c - 1) / (sw / (n - c)), p = D.F.tails(F, [c - 1, n - c])[1];
        return { line: 'ANOVA com ' + c + ' grupos', num: p, result: 'p = ' + f(p, 4), steps: [S('Ache as médias dos grupos', me.map((x) => f(x, 5)).join('; ')), S('Variação entre grupos', 'SQE = ' + f(sb) + ', QM = ' + f(sb / (c - 1))), S('Variação dentro dos grupos', 'SQD = ' + f(sw) + ', QM = ' + f(sw / (n - c))), S('Divida', 'F = ' + f(F))], facts: [K('F', f(F)), K('Graus de liberdade', (c - 1) + ' e ' + (n - c)), K('Com α = 0,05', p < 0.05 ? 'rejeita médias iguais' : 'não rejeita')], plot: plotD(D.F, [c - 1, n - c], [[F, Infinity]]) };
      }
      const A = get('A'), r = A.length, c = A[0].length;
      if (k === 'add' || k === 'sub') { const B = get('B'); need(B.length === r && B[0].length === c, 'A e B precisam ter o mesmo tamanho'); const o = k === 'add' ? 1 : -1; return mt(k === 'add' ? 'A + B' : 'A − B', A.map((x, i) => x.map((y, j) => y + o * B[i][j])), [S('Opere posição por posição', 'c₁₁ = ' + f(A[0][0]) + (o > 0 ? ' + ' : ' − ') + f(B[0][0]) + ' = ' + f(A[0][0] + o * B[0][0]))]); }
      if (k === 'mul') { const B = get('B'); need(B.length === c, 'As colunas de A precisam ser iguais às linhas de B'); const R = mul(A, B); return mt('A · B', R, [S('Multiplique linha por coluna', 'c₁₁ = ' + A[0].map((x, i) => f(x) + ' · ' + f(B[i][0])).join(' + ') + ' = ' + f(R[0][0]))]); }
      if (k === 'tr') return mt('Aᵀ', T(A), [S('Troque linhas por colunas', r + '×' + c + ' vira ' + c + '×' + r)]);
      if (k === 'rk') { const v = elim(A, c).rank; return one('posto(A)', v, [S('Escalone e conte as linhas não nulas', String(v))], [K('Linhas independentes', v + ' de ' + r)]); }
      if (k === 'chi') {
        need(r > 1 && c > 1 && A.flat().every((x) => x >= 0), 'Use contagens não negativas, 2×2 ou maior'); const R = A.map(sum), C = T(A).map(sum), n = sum(R); need(R.every(Boolean) && C.every(Boolean), 'Há uma linha ou coluna zerada'); const E = R.map((x) => C.map((y) => x * y / n)), q = sum(A.flatMap((x, i) => x.map((o, j) => (o - E[i][j]) ** 2 / E[i][j]))), gl = (r - 1) * (c - 1), p = D.Q.tails(q, [gl])[1], mn = Math.min(...E.flat());
        return { line: 'χ² de independência, tabela ' + r + '×' + c, num: p, result: 'p = ' + f(p, 4), steps: [S('Ache os esperados', 'e₁₁ = ' + f(R[0]) + ' · ' + f(C[0]) + ' / ' + f(n) + ' = ' + f(E[0][0])), S('Some (observado − esperado)² / esperado', 'χ² = ' + f(q)), S('Leia a cauda direita', 'com ' + gl + ' grau(s): p = ' + f(p))], facts: [K('χ² (sem correção de Yates)', f(q)), K('V de Cramér', f(Math.sqrt(q / (n * Math.min(r - 1, c - 1))), 5)), K('Menor esperado', f(mn, 5) + (mn < 5 ? ' (abaixo de 5)' : ''))], plot: plotD(D.Q, [gl], [[q, Infinity]]) };
      }
      if (k === 'cov' || k === 'cor') { need(r > 1, 'Use pelo menos duas linhas'); const m = T(A).map((x) => sum(x) / r), X = A.map((x) => x.map((y, j) => y - m[j])), V = mul(T(X), X).map((x) => x.map((y) => y / (r - 1))); if (k === 'cov') return mt('Covariância das colunas', V, [S('Centre cada coluna', 'médias: ' + m.map((x) => f(x, 5)).join('; ')), S('Multiplique e divida por n − 1', 'XᵀX / ' + (r - 1))]); need(V.every((x, i) => x[i] > 0), 'Há uma coluna sem variação'); return mt('Correlação das colunas', V.map((x, i) => x.map((y, j) => y / Math.sqrt(V[i][i] * V[j][j]))), [S('Ache a covariância', 'XᵀX / ' + (r - 1)), S('Divida pelos desvios', 'rᵢⱼ = sᵢⱼ / (sᵢ · sⱼ)')]); }
      sq(A);
      if (k === 'tc') { const v = sum(A.map((x, i) => x[i])); return one('traço(A)', v, [S('Some a diagonal', A.map((x, i) => f(x[i])).join(' + ') + ' = ' + f(v))]); }
      const dt = elim(A, c).det;
      if (k === 'det') return one('det(A)', dt, [r === 2 ? S('Produto das diagonais', f(A[0][0]) + ' · ' + f(A[1][1]) + ' − ' + f(A[0][1]) + ' · ' + f(A[1][0]) + ' = ' + f(dt)) : S('Escalone e multiplique os pivôs', f(dt))], [K('Tem inversa?', dt ? 'sim' : 'não')]);
      if (k === 'eig') { const e = eig(A); return { line: 'Autovalores de A', rows: e.map(([a, b]) => [b ? f(a, 5) + (b < 0 ? ' − ' : ' + ') + f(Math.abs(b), 5) + 'i' : f(a)]), num: e[0][0], result: '', steps: [S('Resolva', 'det(A − λI) = 0')], facts: [K('Soma (traço)', f(sum(A.map((x, i) => x[i])))), K('Produto (det)', f(dt))] }; }
      if (k === 'mk') { need(A.every((x) => x.every((y) => y >= 0) && Math.abs(sum(x) - 1) < 1e-6), 'Cada linha de A precisa somar 1'); const Q = T(A).map((x, i) => [...x.map((y, j) => y - (i === j ? 1 : 0)), 0]); Q[r - 1] = [...Array(r).fill(1), 1]; const e = elim(Q, r); need(e.det !== 0, 'A cadeia tem mais de uma distribuição estacionária'); return mt('Distribuição estacionária', [e.A.map((x) => x[r])], [S('Resolva', 'π · A = π'), S('Imponha', 'a soma de π é 1')]); }
      need(dt !== 0, 'det(A) = 0: não há solução única');
      if (k === 'inv') return mt('A⁻¹', elim(A.map((x, i) => [...x, ...x.map((_, j) => i === j ? 1 : 0)]), r).A.map((x) => x.slice(r)), [S('Confira o determinante', f(dt) + ' ≠ 0'), S('Escalone [A | I] até [I | A⁻¹]', r === 2 ? 'ou troque a diagonal, inverta os outros sinais e divida por ' + f(dt) : 'Gauss-Jordan')]);
      const B = get('B'); need(B.length === r, 'B precisa ter as mesmas linhas que A'); return mt('X em A · X = B', elim(A.map((x, i) => [...x, ...B[i]]), r).A.map((x) => x.slice(r)), [S('Escalone [A | B] até [I | X]', 'Gauss-Jordan')]);
    } }
};
const V0 = { a: '1.96', b: '2.5', q: '0.95', pA: '0.4', pB: '0.5', pAB: '0.2', pAdB: '0.3', pBA: '0.9', pBn: '0.2', evn: '5', n: '5', k: '2', r1: '2', r2: '3', r3: '1', rx: '', rp: '', nv: '', x: '', y: '', x0: '6', i_xb: '52', i_sd: '8', i_n: '25', i_cf: '95', i_k: '18', i_m0: '50', i_p0: '0.5', i_s0: '6', i_xb2: '47', i_sd2: '7', i_n2: '30', i_k2: '12', i_er: '2', i_ep: '0.03', i_pp: '0.5', i_de: '3', i_al: '0.05' };
Object.keys(D).forEach((k) => D[k].def.forEach((v, i) => { V0[k + i] = v; }));
['A', 'B'].forEach((m) => MD[m].forEach((r, i) => r.forEach((v, j) => { V0[m + i + j] = String(v); })));
