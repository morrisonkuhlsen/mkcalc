# Translating Termical

You do not need to know Rust. Copy the table below into the issue of your language, or into a pull
request, and fill in the last column. If you do know Rust, see [Wiring it in](#wiring-it-in).

- Keep whatever is between `{}` exactly as it is: the program puts a number or a name there.
- Keep function names (`C`, `A`, `CR`, `S`, `Φ`, `ln`, `exp`, `Ans`) and symbols.
- Use the terms a statistics teacher in your country would use, not a literal translation.
- Steps are instructions ("Multiply", "Take the square root"): short, addressed to the reader.
- Error messages say what to fix. Keep that part.
- Tell us the **decimal mark** (`1.5` or `1,5`), the **thousands separator** and what separates
  function arguments (`C(5,2)` or `C(5;2)`) in your country.
- Partial translations help too.

## Wiring it in

Each text sits next to its translation, in `frase("português", "english")`, defined in
[`nucleo/src/idioma.rs`](../nucleo/src/idioma.rs). That function takes two languages today, so the first new
language also has to extend it: a new variant in `Idioma`, its code in `comum/src/idioma.rs`, and a third
text. Please comment on the issue before starting, so two people do not do the same work.
`nucleo/tests/idioma.rs` shows how the English version is checked.

## Texts

| English | Portuguese (original) | Your language |
|---|---|---|
| Switch mode | Trocar de modo | |
| Switch between light and dark | Alternar tema claro e escuro | |
| Show or hide the panel | Mostrar ou esconder o painel | |
| Step by step | Passo a passo | |
| History | Histórico | |
| Press = to save a calculation here. | Aperte = para guardar um cálculo aqui. | |
| Back to | Voltar a | |
| Clear history | Limpar histórico | |
| empty | vazio | |
| Delete | Apagar | |
| Clear the field | Limpar o campo | |
| Store the result in memory | Guardar o resultado na memória | |
| Use the value in memory | Usar o valor da memória | |
| Previous field | Campo anterior | |
| Next field | Próximo campo | |
| Change sign | Trocar sinal | |
| Decimal point | Vírgula | |
| Save to the history | Guardar no histórico | |
| {nome} must be between 0 and {maximo} | {nome} precisa estar entre 0 e {maximo} | |
| This count could not be completed | Não foi possível concluir esta contagem | |
| n must be between 1 and {MAXIMO} | n precisa estar entre 1 e {MAXIMO} | |
| The sum a + b + c cannot exceed {MAXIMO} | A soma a + b + c não pode passar de {MAXIMO} | |
| There are two decimal points in the same number: remove one | Há duas vírgulas no mesmo número: para separar valores, use ; | |
| There is a decimal point with no number: write it as 0.5 | Há uma vírgula sem número: escreva como 0,5 | |
| There is an invisible character in the expression: delete it and type again | Há um caractere invisível na expressão: apague e digite de novo | |
| “{palavra}” does not exist here: use √ (sqrt), ln, exp, Φ (phi), C, A or P, CR, π (pi), e or Ans | “{palavra}” não existe aqui: use √ (sqrt), ln, exp, Φ (phi), C, A, CR, π (pi), e ou Ans | |
| The symbol “{c}” is not used here: replace or delete it | O símbolo “{c}” não é usado aqui: troque ou apague | |
| The expression is longer than {MAIOR_TEXTO} characters: split it into parts | A expressão passou de {MAIOR_TEXTO} caracteres: divida a conta em partes | |
| Type an expression | Digite uma expressão | |
| For a power of ten, write ×10^; to multiply by e, write × | Para potência de dez, escreva ×10^; para multiplicar por e, escreva × | |
| The expression is incomplete: a number is missing at the end | A expressão está incompleta: falta um número no fim | |
| The , only separates the values of C, A and CR | O ; só separa os valores de C, A e CR | |
| {} takes a single value | {} pede um valor só | |
| {nome} takes two values separated by a comma, like {nome}(5,2) | {nome} pede dois valores separados por ;, como {nome}(5;2) | |
| Open a parenthesis after {funcao} | Abra um parêntese depois de {funcao} | |
| A number is missing before {simbolo} | Falta um número antes de {simbolo} | |
| There is a ) without its (: delete it or open the parenthesis | Há um ) sem o ( correspondente: apague ou abra o parêntese | |
| , | ; | |
| An operation is missing between two numbers | Falta uma operação entre dois números | |
| There is a number too large in the expression | Há um número grande demais na expressão | |
| This calculation has no result: check the values | Esta conta não tem resultado: confira os valores | |
| Result too large | Resultado grande demais | |
| Ans is empty: first compute, with =, a number that fits in it | Ans está vazio: calcule antes, com =, um número que caiba nele | |
| The factorial | O fatorial | |
| a value only close to  | um valor só perto de  | |
| {quem} takes integers from 0 to 1000, and got {perto}{texto} | {quem} pede inteiros de 0 a 1000, e recebeu {perto}{texto} | |
| Add | Some | |
| Subtract | Subtraia | |
| {titulo}: the difference is in digits that do not fit here | {titulo}: a diferença está em algarismos que não cabem aqui | |
| {titulo}: the smaller term does not reach the digits shown | {titulo}: a parcela menor não chega aos algarismos mostrados | |
| Apply the power of ten | Aplique a potência de dez | |
| Change the sign | Troque o sinal | |
| Compute the factorial | Calcule o fatorial | |
| Multiply | Multiplique | |
| Divide | Divida | |
| Compute the power | Calcule a potência | |
| Take the natural logarithm: the part beyond 1 does not fit here | Calcule o logaritmo natural: o que passa de 1 não cabe aqui | |
| Take the square root | Tire a raiz quadrada | |
| Take the natural logarithm | Calcule o logaritmo natural | |
| Raise e to the value | Eleve e ao valor | |
| Find the area to the left under the standard normal: 1 minus the area to the right, computed directly | Ache a área à esquerda na normal padrão: 1 menos a área à direita, calculada direto | |
| Find the area to the left under the standard normal | Ache a área à esquerda na normal padrão | |
| Count the combinations | Conte as combinações | |
| Count the arrangements | Conte os arranjos | |
| Count the combinations with repetition | Conte as combinações com repetição | |
| {conta} is too small to write: almost 0 | {conta} é pequeno demais para escrever: quase 0 | |
| {conta}: the digits cancelled out, and whether anything is left is unknown | {conta}: os algarismos se cancelaram, e não se sabe se sobra algo | |
| : the result is too small to show | : o resultado é pequeno demais para mostrar | |
| Cannot divide by zero | Não dá para dividir por zero | |
| Zero with a negative exponent is a division by zero: change the base or the exponent | Zero com expoente negativo é divisão por zero: mude a base ou o expoente | |
| A negative base needs an integer exponent | Base negativa pede expoente inteiro | |
| A negative number has no real square root: use a value from 0 up | Não há raiz quadrada real de número negativo: use um valor a partir de 0 | |
| ln takes a number greater than zero | ln pede um número maior que zero | |
| undefined | indefinido | |
| Fill in the field “{campo}” | Preencha o campo “{campo}” | |
| In the field “{campo}”, use a point for decimals and do not separate thousands | No campo “{campo}”, use vírgula nas casas decimais e não separe os milhares | |
| The field “{campo}” takes a number, like 2.5 | O campo “{campo}” pede um número, como 2,5 | |
| The number in the field “{campo}” is too large | O número no campo “{campo}” é grande demais | |
| Factorial | Fatorial | |
| Factorial down to a number | Fatorial até um número | |
| down to | até | |
| “down to” is greater than n: swap the two values | “até” é maior que n: troque os dois valores | |
| Multiply from n down to the chosen number | Multiplique de n até o número escolhido | |
| It is the factorial without the smaller factors | É o fatorial sem os fatores menores | |
| The last factor must be between 1 and n | O último fator precisa estar entre 1 e n | |
| Arrangement (k-permutation) | Arranjo | |
| Combination | Combinação | |
| Combination with repetition | Combinação com repetição | |
| Arrangement with repetition | Arranjo com repetição | |
| Circular permutation | Permutação circular | |
| Permutation with repetition | Permutação com repetição | |
| Derangement | Desarranjo | |
| Stirling, second kind | Stirling de 2ª espécie | |
| Catalan number | Número de Catalan | |
| Counting | Contagem | |
| Factorial, combination, arrangement | Fatorial, combinação, arranjo | |
| Choose one of the functions | Escolha uma das contas do teclado | |
| The field “{rotulo}” takes an integer from {menor} to {maior} | O campo “{rotulo}” pede um inteiro de {menor} a {maior} | |
| Multiply from n down to 1 | Multiplique de n até 1 | |
| 0! = 1 by definition | 0! = 1 por definição | |
| Fix one element and permute the rest | Fixe um elemento e permute o resto | |
| Count the orderings with no one in their own place | Conte as trocas sem ninguém no próprio lugar | |
| !0 = 1 by definition | !0 = 1 por definição | |
| !1 = 0: a single element has nowhere to go | !1 = 0: um elemento só não tem para onde ir | |
| Use the formula | Use a fórmula | |
| C(2n, n) / (n + 1) = C({}, {n}) / {} | C(2n; n) / (n + 1) = C({}; {n}) / {} | |
| A({n}, {k}) | A({n}; {k}) | |
| Order matters, no repetition | A ordem importa e não repete | |
| C({n}, {k}) | C({n}; {k}) | |
| Order does not matter, no repetition | A ordem não importa e não repete | |
| Choose nothing out of nothing | Escolha nada entre nada | |
| CR(0, 0) = 1: there is only one way | CR(0; 0) = 1: há um jeito só | |
| CR(0, 0) | CR(0; 0) | |
| CR({n}, {k}) | CR({n}; {k}) | |
| Order does not matter, repetition allowed | A ordem não importa e pode repetir | |
| C(n + k − 1, k) = C({total}, {k}) | C(n + k − 1; k) = C({total}; {k}) | |
| Order matters, repetition allowed | A ordem importa e pode repetir | |
| nᵏ = 0^0, which is 1 by convention | nᵏ = 0^0, que vale 1 por convenção | |
| S({n}, {k}) | S({n}; {k}) | |
| Count the partitions into k non-empty groups | Conte as partições em k grupos não vazios | |
| S(n, k) = k · S(n−1, k) + S(n−1, k−1) | S(n; k) = k · S(n−1; k) + S(n−1; k−1) | |
| Add up the repetitions | Some as repetições | |
| Divide by the swaps between equals | Divida pelas trocas entre iguais | |
| Cancel the repeated factors | Cancele os fatores repetidos | |
| Compare k with n | Compare k com n | |
| k is greater than n: there is no way to choose | k é maior que n: não há como escolher | |
| Exact result | Resultado exato | |
| A number with {digitos} digits | Número com {digitos} dígitos | |
| Add | Somar | |
| Subtract or change sign | Subtrair ou trocar o sinal | |
| Times | Vezes | |
| Divide | Dividir | |
| Power | Potência | |
| Open parenthesis | Abrir parêntese | |
| Close parenthesis | Fechar parêntese | |
| Separator | Separador | |
| Square root | Raiz quadrada | |
| Standard normal CDF | Acumulada da normal padrão | |
| Natural logarithm | Logaritmo natural | |
| Exponential | Exponencial | |
| The number pi | Número pi | |
| The number e | Número e | |
| Last saved result | Último resultado guardado | |
| Expression | Expressão | |
| Free calculation with + − × ÷ and functions | Conta livre com + − × ÷ e funções | |
| expression | expressão | |
| As a fraction | Como fração | |
| As a percentage | Em porcentagem | |
| Continue in the same order | Continue na mesma ordem | |
| … {omitidos} more operations, which do not fit here | … mais {omitidos} contas, que não cabem aqui | |
| save | guarda | |
| functions | funções | |
| modes | modos | |
| history | histórico | |
| quit | sai | |
| copy | copia | |
| Result copied. F8 again copies it with the expression | Resultado copiado. F8 de novo copia com a conta | |
| Expression and result copied | Conta e resultado copiados | |
| Result | Resultado | |
| theme | tema | |
| field | campo | |
| clear | limpa | |
| use | usa | |
| move | anda | |
| back | volta | |
| restore | volta à conta | |
| clear all | apaga tudo | |
| open | abre | |
| panel | painel | |
| steps | passos | |
| Press Enter to save a calculation here. | Aperte Enter para guardar um cálculo aqui. | |
