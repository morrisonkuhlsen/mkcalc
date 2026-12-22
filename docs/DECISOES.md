# Decisões

Registre aqui o que foi decidido e por quê, uma linha por decisão, a mais nova em cima.

- Uma tag `v1.2.3` compila e publica o programa de terminal para cinco alvos. O arquivo não leva a versão no nome, para o link do README valer sempre. A janela ainda não entra. Só runners gratuitos e nenhum artefato guardado no Actions, a pedido do Dante.
- A tecla `n·…·m` é o fatorial que para num número: 60 até 55. Vale o mesmo que `A(60;6)`, mas a pessoa diz onde parar, e não quantos fatores quer. Pedido do Dante.
- `sqrt`, `phi` e `pi` viram o símbolo já no campo, para a pessoa ver o que a calculadora entendeu. `P(n;k)` fica como foi digitado, e a conta e os passos mostram `A`, o nome da tecla.
- F8 copia, na janela e no terminal; Ctrl+C no terminal já é sair. O texto copiado leva o menos do teclado, que planilhas e programas entendem. No terminal vai por OSC 52, e não há como saber se ele obedeceu.
- Com uma conta na linha de comando, ou com a entrada vinda de um pipe, o `termical` responde e sai. Num pipe, cada linha é uma conta. As chaves do JSON são em inglês nos dois idiomas.
- O tema inicial no terminal vem da cor de fundo que ele informa (OSC 11). A pergunta dos atributos (DA1) vai atrás dela só para saber quando parar de esperar.
- O programa se chama Termical, escolha do Dante; antes era MK Calc. No crates.io o nome está livre; no PyPI e no npm, não.
- `CHANGELOG.md` em inglês, como o README, no formato Keep a Changelog: diz o que muda para quem usa, não o que mudou no código.
- No Windows Terminal, que não fala o protocolo do kitty, a logo vai em Sixel, se o terminal responder que tem (1.22 ou mais novo). Ele também conta como terminal de 24 bits, embora não defina `COLORTERM`.
- Versão de terminal na pasta `tui/` (crate e programa `termical`), com `ratatui`, ao lado da janela e sobre o mesmo `nucleo`. O Dante aprovou a dependência. `cargo run -p termical` abre.
- `comum` guarda o estado da calculadora e as cores, para a janela e o terminal se comportarem igual. Não conhece `egui` nem `ratatui`.
- A calculadora fala português e inglês, a pedido do Dante. O português é o original; cada frase fica ao lado da tradução, em `frase(pt, en)` de `nucleo::idioma`. O idioma vem do sistema ou de `--lang` e `TERMICAL_LANG`; sem pista nenhuma, a janela abre em português e o terminal em inglês.
- Em inglês a marca decimal é o ponto e a vírgula separa valores. O `;` também separa.
- No terminal a logo é a imagem original, no protocolo gráfico do kitty (Ghostty, kitty, WezTerm). Desenhada com caracteres, o disco virava uma cruz. Sem imagem ou sem espaço, fica só o nome no título.
- O terminal tem o mesmo teclado numérico da janela, clicável: pedido do Dante. Num terminal baixo demais ele some, e a pessoa digita. Das funções, esconde as que se digitam direto, como `+` e `(`. Sem cores de 24 bits, usa as do próprio terminal.
- Restaurar uma conta que usa Ans devolve também o Ans dela. Senão `=` ou um dígito a mais mudaria o número na tela.
- Fase 1. Visual minimalista, sem fundo nas teclas, a pedido do Dante: regras na seção Estilo do DESIGN, que valem acima das telas.
- Fase 1. A logo da MorrisonKühlsen fica no canto de cima do visor, na cor de texto secundário, e some quando a conta precisa do espaço. Pedido do Dante; o lugar foi escolha da sessão.
- Fase 1. As teclas ficam encostadas, sem divisória: pedido do Dante ao ver a janela.
- Fase 1. Produto implícito tem a mesma precedência de × e ÷, da esquerda para a direita: 1÷2π = (1÷2)×π. O passo a passo mostra a ordem.
- Fase 1. Todo valor intermediário da Expressão precisa caber em `f64`: 1000!÷998! dá "Resultado grande demais". Conta com números maiores fica em Contagem.
- Fase 1. Na Expressão, o que é racional (decimais, + − × ÷, potência inteira, !, C, A, CR) é fração exata. Só √, ln, exp, Φ e potência não inteira são aproximados, cada um com o seu erro máximo, e o visor só mostra algarismos garantidos. Somar em `f64` e zerar a sobra foi tentado e o fiscal reprovou: 100!−100!+1 dava 0.
- Fase 1. Zero só aparece quando é provado. Se o cancelamento leva todos os algarismos, como em exp(40)+2−exp(40), a Expressão recusa e explica.
- Fase 1. Função que dá menos que o menor `f64`, como exp(−800) ou Φ(−39), é recusada como "pequeno demais", em vez de mostrar 0 e passar um zero falso ao Ans.
- Fase 1. Ans é o número que o visor mostrou: se tem até 15 algarismos, vale como decimal exato.
- Fase 1. Para x > 0, Φ(x) é guardado como 1 menos a cauda. Assim a cauda sobrevive em 1−Φ(8), −Φ(8)+1 ou Φ(9)−1.
- Fase 1. `valor` é `Option<f64>`: 1000! e tudo que é menor que 2,2×10^−308 aparecem no visor, mas não cabem em `f64` com todos os algarismos e não vão para MS nem Ans. Depois do `=`, Ans fica vazio; nunca guarda o de uma conta anterior.
- Fase 1. A tecla diz se escolhe a conta ou se insere texto (`Acao`), e o campo diz se é número ou texto (`TipoCampo`). Assim a janela não precisa saber qual é o modo.
- Fase 1. CR(0;0) = 1 e CR(0;k) = 0 para k > 0; permutação circular pede n ≥ 1.
- Fase 1. Stirling vai até n = 200, como no ESPEC, e não até 1000, como diz o resumo do PLANO.
- Fase 1. O histórico fica só em memória; salvar é da fase 7.
- "Rust puro" quer dizer: `nucleo` sem nenhuma dependência; `app` só com `eframe`. Uma crate nova no `app` precisa do sim do Dante.
- Gráficos desenhados com o pintor do `egui`, sem `egui_plot`: são quatro formas simples e uma dependência a menos.
- Os argumentos do harness são `f64`, no mesmo formato para todos os modos, para o teste não depender da interface.
- Testes esperam erro relativo, para que caudas pequenas contem tanto quanto valores grandes.
- `nucleo` e `app` são nomes internos.
