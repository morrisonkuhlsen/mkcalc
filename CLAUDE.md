# Calculadora de estatística e probabilidade

Calculadora de mesa em Rust com nove modos: Probabilidade, Eventos, Variável aleatória, Contagem, Expressão, Dados, Regressão, Inferência, Matrizes. Quem usa é estudante e profissional de estatística, em português do Brasil.

## Onde está cada coisa
- `docs/PLANO.md`: fases e critérios. `docs/ESPEC.md`: o que cada tecla calcula. `docs/DESIGN.md`: a tela. `docs/DECISOES.md`: o porquê.
- `nucleo/`: todo o cálculo. Sem dependências, sem interface, sem E/S.
- `app/`: a janela em `eframe`. Sem fórmula estatística.
- `referencia/`: valores certos, com 60 dígitos nas distribuições. Protegido.
- `FASE`: última fase concluída. Protegido.

## Comandos
- `./scripts/verificar.sh rapido N`: só o núcleo, com a referência até a fase N. Use sempre que mexer nele.
- `./scripts/verificar.sh N`: tudo, inclusive a janela.
- `cargo run -p app`: abre a janela.
- `./scripts/avancar.sh`: conclui a fase.

## Regras
- O número errado é o pior defeito deste projeto. Se um teste de referência falha, o código está errado até prova em contrário. Não afrouxe tolerância, não pule caso, não ponha valor fixo no código.
- `nucleo/src/referencia.rs` só chama a função que a tecla usa. Nenhuma conta mora ali.
- Calcule cada cauda direto. Nunca `1 - cdf(x)` para uma cauda pequena; use `ln_1p`, `exp_m1` e logaritmos onde houver perda.
- Cada fórmula numérica não óbvia cita a fonte em comentário (livro e seção, ou número da DLMF).
- Entrada do usuário nunca causa `panic`: devolve `Erro` com mensagem que diz o que corrigir.
- Um modo novo implementa `Modo` e entra em `modos()`. A interface não tem `match` por modo.
- Nomes, comentários e mensagens em português. Comentário explica o porquê.
- `eframe` está na 0.38 e mudou: `App` agora tem `fn ui(&mut self, ui, frame)`, não `update`. Leia a fonte em `~/.cargo/registry/src/` ou em docs.rs antes de escrever código de janela.

## Agentes
Eles não conversam entre si: a sessão principal passa a cada um o arquivo, o trecho do ESPEC e o critério.

| Agente | Dono de |
|---|---|
| arquiteto | contrato `Modo`, analisador de expressão, estado do `app`, `Cargo.toml` |
| matematico | inteiro grande, combinatória, funções especiais, álgebra linear |
| probabilista | distribuições, quantis, Eventos, Variável aleatória, Markov |
| estatistico | Dados, Regressão, Inferência, χ² e ANOVA |
| interface | tudo o que se desenha em `app/` |
| testador | testes de propriedade e de borda |
| fiscal | parecer da fase; não corrige nada |

Chame um especialista quando a tarefa for da área dele e render um arquivo ou mais. Para mudança pequena, faça direto. Dois agentes nunca editam o mesmo arquivo ao mesmo tempo.

## Como relatar
Diga o que passa, o que falha e o que não foi testado. "Pronto" só com a saída do `verificar.sh` da fase. A janela não tem teste automático: diga o que você abriu e conferiu, ou que não conseguiu abrir.
