# Especificação

O protótipo em `docs/prototipo/` mostra o comportamento, os rótulos e os textos do passo a passo.
Ele não é modelo de precisão nem de arquitetura: em conflito, vale este arquivo e, acima dele, `referencia/`.

## Convenções que mudam resultado
- Número na tela: vírgula decimal, ponto de milhar só em contagem exata, `;` separa argumentos.
- Normal: os campos são μ e **σ**. Na linha do visor escreva `N(100; 15²)`.
- Gama: forma α e **taxa** β. Exponencial: taxa λ. Weibull: forma k e escala λ.
- Geométrica e binomial negativa contam **tentativas** até o sucesso (começam em 1 e em r). O R conta fracassos.
- Quartis: interpolação linear na posição (n − 1)·p (tipo 7 do R).
- Curtose: excesso, com a normal em 0. Assimetria e curtose usam momentos populacionais.
- Spearman com posto médio nos empates.
- IC de proporção: Wilson no visor, Wald nos fatos. Duas médias: sempre Welch.
- p bilateral em χ² e F: o dobro da menor cauda, limitado a 1.
- χ² de independência sem correção de Yates.
- Quantil discreto: menor k com P(X ≤ k) ≥ p.

## Modos, teclas e formato em `referencia/`

Os argumentos vêm na ordem dos campos. A função pública é `nucleo::referencia`.

### Contagem — `exato(id, args)`
`fat` n · `ate` n m = n·(n−1)·…·m, com 1 ≤ m ≤ n · `arr` n k · `comb` n k · `rep` n k · `pot` n k · `circ` n · `pr` a b c = (a+b+c)!/(a!b!c!) · `des` n · `sti` n k (Stirling de 2ª espécie, n até 200) · `cat` n.
`k > n` em `arr`, `comb` e `sti` dá 0. 0! = 1. 0⁰ = 1.

### Expressão — `expressao(texto)`
- Operadores `+ − × ÷ ^ !`, parênteses, `π`, `e`, `Ans`, funções `√ ln exp Φ C A CR`.
- `^` associa à direita e vem antes do sinal: `−2^2` = −4 e `2^−1` = 0,5.
- Produto implícito: `2π`, `2(3+1)`. Fatorial repetido: `3!!` = (3!)! = 720.
- `,5` vale 0,5. Parêntese final esquecido é fechado sozinho; parêntese sobrando é erro.
- Na digitação, aceite também `-`, `*`, `/` do teclado e troque pelo símbolo.

### Probabilidade — `numerico("<D>.<função>", [parâmetros…, x ou p])`
Funções: `pdf` (contínua) ou `pmf` (discreta), `cdf`, `sf` = P(X > x), `quantil`. Também `ln_gama`.

| Id | Distribuição | Parâmetros |
|---|---|---|
| N | Normal | μ σ |
| t | t de Student | ν (aceita não inteiro) |
| Q | Qui-quadrado | ν |
| F | F de Snedecor | ν₁ ν₂ |
| U | Uniforme | mín máx |
| E | Exponencial | λ |
| G | Gama | α β |
| B | Beta | α β |
| L | Log-normal | μ e σ do logaritmo |
| W | Weibull | k λ |
| Bin | Binomial | n p |
| P | Poisson | λ |
| Geo | Geométrica | p |
| BN | Binomial negativa | r p |
| H | Hipergeométrica | N K n |

Teclas extras: `1−P` troca pelo evento complementar; `P→x` liga o quantil.

### Eventos — `numerico(id, args)`
`un` P(A) P(B) P(A∩B) · `cond` P(A∩B) P(B) · `inter` P(A|B) P(B) · `tot` e `bay` P(A) P(B|A) P(B|Aᶜ) · `comp` P(A) · `dif` P(A) P(A∩B) · `um` p n · `odds` P(A).
A tecla `ind` responde Sim ou Não e fica fora da referência: teste à parte.

### Variável aleatória — `va.E va.E2 va.V va.DP va.H`
Args: x₁ p₁ x₂ p₂ … Entropia em bits.

### Dados — `dad.<id>`
Args: a lista. `m` média, `med`, `mo` (devolve todas as modas em ordem), `s`, `s2`, `q1`, `q3`, `iq`, `cv` (fração), `ep`, `sp` desvio populacional, `mg`, `mh`, `as`, `cu`.
Na colagem, vírgula seguida de espaço separa; vírgula entre dígitos é decimal.

### Regressão — `reg.<id>`
Args: x₁ y₁ x₂ y₂ … `r b1 b0 r2 cov rs se tb pb`. `reg.prever` recebe o x novo antes dos pares.

### Inferência — `numerico(id, args)`
Confiança em %, sucessos como contagem. Intervalo devolve [de, até]; teste devolve [estatística, p bilateral].

| Id | O quê | Args |
|---|---|---|
| im | IC μ (t) | média s n conf |
| ip | IC p (Wilson) | sucessos n conf |
| iv | IC σ² | s n conf |
| idm | IC μ₁−μ₂ (Welch) | m₁ s₁ n₁ m₂ s₂ n₂ conf |
| idp | IC p₁−p₂ (Wald) | x₁ n₁ x₂ n₂ conf |
| tm | teste μ | média s n μ₀ |
| tp | teste p (z, erro sob H₀) | sucessos n p₀ |
| tv | teste σ² | s n σ₀ |
| t2 | teste μ₁=μ₂ (Welch) | m₁ s₁ n₁ m₂ s₂ n₂ |
| tp2 | teste p₁=p₂ (combinado) | x₁ n₁ x₂ n₂ |
| tf | teste σ₁=σ₂, F = s₁²/s₂² | s₁ n₁ s₂ n₂ |
| nm, np | n mínimo | σ erro conf · p erro conf |
| pw | poder do z bilateral | diferença σ n α |
| dc | d de Cohen, desvio combinado | m₁ s₁ n₁ m₂ s₂ n₂ |

### Matrizes — `numerico(id, args)`
Cada matriz entra como: linhas, colunas, elementos por linha. O resultado sai por linha.
`add sub mul` A B · `inv tr det tc rk` A · `eig` A, reais em ordem decrescente · `eig_complexo` A, pares (real, imaginário) · `sol` A B resolve AX = B · `chi` A devolve [χ², p] · `ano` grupos, tamanhos, valores devolve [F, p] · `cov cor` A, colunas são variáveis · `mk` A, linhas somam 1.
`eig` e `eig_complexo` são uma tecla só na tela (λ).

## Mensagens de erro
Dizem o que corrigir, em português, sem jargão de código: "O desvio σ precisa ser maior que zero". Nunca mostre NaN, inf ou erro do Rust.
