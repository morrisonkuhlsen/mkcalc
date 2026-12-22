# Plano

`FASE` guarda a última fase concluída. A fase em andamento é `FASE + 1`. Uma fase por sessão.

Uma fase termina quando as três condições valem:
1. `./scripts/verificar.sh N` passa inteiro.
2. O agente `fiscal` grava `docs/pareceres/fase-N.md` com `Veredito: aprovado` na primeira linha.
3. `./scripts/avancar.sh` roda sem erro.

| Fase | Entrega | Referência | Quem lidera |
|---|---|---|---|
| 1 | Janela, teclado, tema, Contagem, Expressão | 55 exatos + 33 expressões | arquiteto, matematico, interface |
| 2 | Probabilidade: 15 distribuições, quantil, gráfico | 320 casos | matematico, probabilista |
| 3 | Eventos e Variável aleatória | 16 casos | probabilista |
| 4 | Dados e Regressão | 63 casos | estatistico |
| 5 | Inferência | 15 casos | estatistico |
| 6 | Matrizes, χ² de independência, ANOVA, Markov | 21 casos | matematico, estatistico, probabilista |
| 7 | Acabamento e versão 0.1 | sem arquivo novo | arquiteto, interface |

## Fase 1
- Inteiro grande próprio, sem sinal: soma, produto, potência, divisão exata, texto decimal, conversão para f64 e notação científica.
- Contagem: as 10 teclas do ESPEC, com n e k de 0 a 1000. Resultado exato no painel até 320 dígitos.
- Expressão: analisador próprio (descida recursiva), com as regras do ESPEC. A função Φ já pede `erfc` com precisão de cauda: Φ(−8) está na referência.
- Janela que desenha qualquer `Modo` a partir do contrato: menu, visor, campos, teclas de função, teclado, painel.
- Pronto quando: `C(60;6)` = 50.063.860 pelo teclado e pelo mouse, e 1000! não trava a janela.

## Fase 2
- `ln_gama`, gama incompleta (P e Q) e beta incompleta, cada cauda calculada direto.
- 15 distribuições com densidade, `cdf`, `sf`, quantil, média e desvio. Eventos ≤, <, ≥, > e a…b.
- Gráfico com a região pintada; barras nas discretas.
- Pronto quando: P(X > 8) na normal dá 6,2210e−16, e não zero.

## Fase 3
- As 10 teclas de Eventos, com mensagens para entradas impossíveis (P(A∩B) maior que P(A), por exemplo).
- Variável aleatória a partir de tabela; recusa P(x) que não soma 1.

## Fase 4
- 15 medidas de Dados e 10 de Regressão, colagem de listas, histograma e dispersão com reta.
- Soma de quadrados estável: dados como 1000000,1; 1000000,2 não podem perder precisão.

## Fase 5
- 5 intervalos, 6 testes, 2 tamanhos de amostra, poder e d de Cohen.
- Todo teste mostra H₀, estatística, graus de liberdade, p bilateral e os dois p unilaterais.

## Fase 6
- Matrizes de 1×1 a 4×4, com escalonamento por pivô parcial e autovalores reais e complexos.
- Matriz singular dá mensagem, nunca infinito.

## Fase 7
- Histórico e tema salvos entre sessões, atalhos de teclado completos, ícone, versão de release para Linux e Windows.
- Revisão do fiscal sobre o projeto inteiro, não só a última fase.

## Fora do escopo da 0.1
Regressão múltipla, testes não paramétricos, séries temporais, multivariada, importar CSV. São assunto do MK Sigma.
