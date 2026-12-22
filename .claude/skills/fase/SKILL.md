---
name: fase
description: Executa a próxima fase do plano, da leitura até o parecer do fiscal. Use quando o Dante pedir para fazer ou continuar uma fase.
disable-model-invocation: true
---
1. Leia `FASE`; a fase da vez é N = FASE + 1. Leia essa fase no PLANO, os trechos do ESPEC e, se houver tela, o DESIGN.
2. Rode `./scripts/verificar.sh N` e `git status`. As falhas da referência são a lista de trabalho; trabalho já começado se continua, não se refaz.
3. Mostre ao Dante um plano curto: arquivos, agentes, ordem e dúvidas que mudam o resultado. Se ele já pediu para seguir direto, siga.
4. Construa de baixo para cima: funções de base, modo, tela. Passe a cada agente só o que é dele, com o critério de aceite. Áreas sem arquivo em comum podem andar juntas.
5. Rode o harness depois de cada bloco. A mesma falha três vezes: pare, explique o que tentou e peça ajuda ao `matematico` ou ao Dante.
6. Com a referência verde, chame o `testador`; corrija o que ele achar.
7. Chame o `fiscal`. Reprovado: corrija e chame de novo, até duas vezes; depois disso, leve ao Dante.
8. Rode `./scripts/avancar.sh`, anote decisões em `docs/DECISOES.md` e proponha a mensagem do commit. Só faça commit se ele pedir.
9. Relate em poucas linhas: o que funciona, o que não foi conferido e o que ele deve olhar na janela. Não comece a fase seguinte.
