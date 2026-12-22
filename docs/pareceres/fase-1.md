Veredito: aprovado

Quinto parecer da fase 1. O defeito do quarto (Ans com valor de conta antiga) foi corrigido. Passei `app/src/estado.rs` inteiro a limpo. Não achei número errado, regra do CLAUDE.md violada nem item do ESPEC faltando. Ficam seis defeitos de uso, um médio e cinco baixos, listados abaixo.

A janela não foi aberta por mim em nenhuma das cinco rodadas: veja "Não conferido".

## Provas

- `./scripts/verificar.sh 1`: sete etapas `ok`, "tudo certo", em 34 s.
- Protegidos: `git diff 4b276e3` vazio em `referencia/`, `FASE`, `nucleo/tests/referencia.rs`, `scripts/`, `.claude/`, `CLAUDE.md`, ESPEC e PLANO. Nenhum commit novo.
- `nucleo/src/referencia.rs`: só chamadas. Não achei valor de teste fixo no código. `#[allow]` só nos testes.
- Varredura de contas: 8.000 expressões novas contra um avaliador em Python com 130 algarismos. Nenhum número errado; o script apontou 15 diferenças, abri as 15 e todas são limite dele. Não cobre resultados abaixo de 1e−280.
- Varredura do estado: `estado.rs` rodado fora da janela, com os modos reais e 720.000 comandos sorteados. Nenhum pânico. Conferido a cada comando:
  - tecla apagada não muda nada;
  - o topo do histórico é o que está no visor, e o histórico não passa de 12;
  - restaurar devolve o resultado guardado;
  - MS e MR voltam ao mesmo número nos dois tipos de campo;
  - no fim de cada sequência, Ans é o valor do último `=`.

Contas fora da referência:

| Entrada | Obtido | Esperado | Via | |
|---|---|---|---|---|
| S(150;41) | 8455797244189068104418166030384703639703… | iguais, 40 primeiros dígitos | Python, soma alternada | certo |
| CR(613;288) | 2993411659133143904445388101958722922564… | iguais, 40 primeiros dígitos | Python, C(900;288) | certo |
| Φ(−11,5) (cauda) | 6,595771446e−31 | 6,59577144611367e−31 | R | certo |
| 1−Φ(7,7) (cauda) | 6,803311541e−15 | 6,80331154077396e−15 | R | certo |
| √(17)×ln(13)−exp(1,25) | 7,085214168 | 7,08521416771223 | R | certo |
| C(41;17)÷C(40;16) | 2,411764706 e 41/17 | 41/17 | à mão | certo |
| 0,7^700 | 3,703633553e−109 | 3,7036335534589e−109 | R | certo |
| Circ(1), CR(0;0) (borda) | 1 e 1 | 1 e 1 | à mão, segundo parecer | certo |
| `5!` `=`, `1000!` `=`, `Ans` | recusa, "Ans está vazio" | recusa | sequência em `estado.rs` | certo |

Passo a passo refeito, `(exp(3)−20)^2÷Φ(−2)` (segundo parecer): 0,0855369231877; ao quadrado 0,00731656522841; ÷ 0,0227501319481792 = 0,321605397502. Confere. Os passos do núcleo não mudaram desde o quarto parecer.

`app/src/estado.rs`, item por item: campo fresco, ⌫, ±, vírgula, zero à esquerda, limites de 12 e 60, volta circular dos campos, troca de tecla e de modo, memória, histórico sem repetição e `=` repetido fazem o que o DESIGN pede, salvo o que está abaixo.

## Defeitos (gravidade, arquivo e linha, como reproduzir)

Nenhum reprova.

**1. Média: a conta restaurada muda quando se aperta `=` ou se edita.** `app/src/estado.rs:388` e `:433`.
Restaurar usa o Ans daquela conta (linha 421), mas a tecla seguinte troca para o Ans atual.
- `5` `=`, `Ans×2` `=` (10), `100` `=`, clicar em `Ans×2` no histórico: mostra 10. `=` muda o visor para 200 e guarda 200.
- No mesmo ponto, digitar `+1` mostra 201, e não 11.
- Com `1000!` `=` no lugar de `100` `=`, o 10 restaurado vira "Ans está vazio" ao apertar `=`.

Não é número errado: 200 é `Ans×2` com o Ans de agora, e o passo mostra `100 × 2`. Mas a tecla se chama "Guardar no histórico" e guarda outra coisa. Sugestão: restaurar também o Ans.

**2. Baixa: voltar ao modo refaz a conta com o Ans novo.** `app/src/estado.rs:433`.
`5` `=`, `Ans+1` `=` (6), ir a Contagem e voltar: o visor mostra 7 sem ninguém editar.

**3. Baixa: MR gruda no número que já está no campo de texto.** `app/src/estado.rs:367`.
Com 120 na memória, `2` MR vira `2120`, e MR `3` vira `1203`. Com −3 na memória, `2` MR vira `2(−3)`, que é produto. O texto fica à vista, e o protótipo faz igual.

**4. Baixa: tecla acesa sem efeito.** `app/src/estado.rs:297`.
Com o campo de texto perto de 60 caracteres, MR e as teclas de função não cabem e não fazem nada, sem se apagar nem avisar. O mesmo vale para dígito além de 12 no campo numérico. O DESIGN pede tecla sem uso apagada.

**5. Baixa: a mensagem do Ans vazio não é exata.** `nucleo/src/expressao.rs:704`.
"(de 10^−307 a 10^308)" lido ao pé da letra exclui 0 e negativos, que cabem: `0` `=` e `−5` `=` funcionam. Também soa técnico para quem só ainda não apertou `=`. Bastaria algo como "Ans está vazio: a última conta não deixou um número que caiba nele".

**6. Baixa: MR com valor de 17 algarismos.** `nucleo/src/formato.rs`, `para_campo`.
C(60;30), MS e, em Expressão, `MR−C(60;30)` dá −4: a memória guarda o `f64` mais próximo, e o campo o escreve como decimal exato. A conta escrita está certa. Com `Ans` a mesma conta é recusada.

## Não conferido

- **A janela ao vivo.** Não abri o programa nem usei a janela do Dante. Mouse, teclado físico, foco, realce e dicas ficam só com os testes simulados. As capturas que vi são as do segundo parecer. C(60;6) por teclado e mouse e 1000! sem travar passam nos testes simulados; vale repetir à mão.
- A tela com erro e a tela com resultado longo no visual novo, e a janela em 800×800 e 400×800.
- Se a logo é a versão oficial da MorrisonKühlsen.
- Os símbolos `χ² ᵀ ŷ` na tela, `^` e `√` com tecla morta, leitor de tela, outra escala de tela e Windows.
- Como Ans se comporta com resultado que é intervalo, matriz ou texto: nenhum modo desta fase tem. Pelo código, `=` deixa Ans vazio.
- Aba Gráfico (fase 2), histórico salvo (fase 7) e versão de terminal: fora desta fase.
