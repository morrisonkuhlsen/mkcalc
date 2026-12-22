# Interface

Veja `docs/telas/*.png` antes de mexer na tela. A organização lembra a calculadora científica do Windows 10, mas a aparência é própria: não copie ícones, nomes nem cores da Microsoft.

## Estrutura
Janela de 800×800, ou 400×800 com o painel fechado. De cima para baixo, na coluna de 400:
1. Barra: menu ☰, nome do modo, memória, tema, painel.
2. Visor à direita: linha pequena com a conta e resultado grande, que encolhe para caber.
3. Campos do modo: até 5 em uma linha, 6 ou mais em duas. Sem caixa: só uma linha embaixo, de 2 px na cor de destaque no campo ativo.
4. Teclas de função: 5 por linha, 44 de altura. A escolhida fica na cor de destaque, com um traço curto embaixo.
5. Teclado: 5×4, 56 de altura, sem fundo e sem divisória; só o `=` é cheio, `=` ocupa duas colunas. Nos modos com lista, `=` vira `Incluir`.

Painel de 400: Gráfico, Passo a passo, e Histórico ou Valores. Sem gráfico, a aba some.
O menu cobre a coluna e lista os nove modos com uma linha de descrição.

## Estilo
Minimalista, a pedido do Dante depois de ver a primeira janela; onde as telas em `docs/telas/` diferem disto, vale isto.
- Uma superfície só: tecla, campo e item de menu não têm fundo, que aparece apenas sob o ponteiro.
- O que não é resultado nem número fica na cor de texto secundário.
- Peso normal no resultado e nos números; o negrito fica para o `=` e a função escolhida.
- Conteúdo alinhado à margem de 20; a separação vem do espaço, não de linha.
- Logo da MorrisonKühlsen no canto de cima do visor.

## Cores

| Uso | Claro | Escuro |
|---|---|---|
| fundo | #eff1f5 | #1e1e2e |
| fundo de dica | #e1e5ec | #313244 |
| linha fina | #ccd0da | #313244 |
| texto | #303446 | #cdd6f4 |
| texto secundário | #5c5f77 | #a6adc8 |
| destaque | #b84a00 | #fab387 |
| texto sobre o destaque | #ffffff | #11111b |
| barras fora do evento | #acb0be | #585b70 |
| erro | #b00d2f | #f38ba8 |

Uma cor de destaque só: tecla ativa, `=`, região do evento, reta e média.

## Letra
JetBrains Mono (licença OFL) embutida no executável, 400, 500 e 700, com o arquivo da licença junto. Resultado 48, tecla de número 22, campo 18, função 14, apoio 13.
Confira na tela os símbolos `Φ χ² ⁻¹ ᵀ ₁ ŷ ⌫ →`; o que faltar na fonte vira desenho ou outro rótulo.

## Comportamento
- Recalcula a cada tecla. Conta pesada não pode travar: acima de 8 ms, guarde o resultado e só refaça quando a entrada mudar.
- Ao entrar num campo, o primeiro dígito substitui o valor; ⌫ e ± editam o que está lá.
- Teclado físico: dígitos, vírgula ou ponto, ⌫, Esc fecha o menu, Tab e setas trocam de campo, Enter vale `=`.
- `MS` guarda o resultado e `MR` usa no campo ativo, inclusive em outro modo.
- Histórico: 12 itens; clicar restaura modo, tecla e campos.
- Tecla sem uso no momento fica apagada e desativada.
