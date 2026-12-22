# Prompts

## 1. Primeira sessão — cole isto no Claude Code, na pasta do projeto

```text
Vamos construir uma calculadora de mesa de estatística e probabilidade em Rust puro, para estudantes e profissionais, em português do Brasil. O esqueleto já compila e o harness já funciona: seu trabalho é preencher o cálculo e a janela, fase por fase.

Leia nesta ordem: CLAUDE.md, docs/PLANO.md, docs/ESPEC.md, docs/DESIGN.md, docs/DECISOES.md, nucleo/src/modo.rs, nucleo/src/referencia.rs, nucleo/tests/referencia.rs. Olhe as imagens em docs/telas/. O protótipo em docs/prototipo/ serve para tirar dúvida de comportamento e de texto.

O que importa, em ordem:
1. Todo número certo, inclusive em caudas pequenas e bordas. A pasta referencia/ decide o que é certo.
2. A pessoa entender de onde o resultado saiu, pelo passo a passo.
3. Uma janela rápida, igual em espírito às telas.

Use os agentes especialistas do projeto na área de cada um: arquiteto (software), matematico, probabilista, estatistico, interface, testador e, no fim da fase, fiscal. Você coordena, integra e responde pelo resultado.

Nesta sessão, faça só a fase 1, seguindo os passos de .claude/skills/fase/SKILL.md. Antes de escrever código, me mostre:
- o plano em até 15 linhas, com arquivos e quem faz o quê;
- qualquer contradição que encontrar entre os documentos;
- as dúvidas em que a minha resposta muda o que você vai construir.

Depois do meu ok, vá até o fim da fase sem parar para pedir confirmação de cada passo. Pare só se precisar de dependência nova, de mudar algo protegido ou se a mesma falha resistir a três tentativas.

A fase termina com ./scripts/avancar.sh passando. No relato final, separe o que está provado pelo harness, o que você conferiu abrindo a janela e o que ninguém conferiu.
```

## 2. Sessões seguintes

```text
/fase
```

Comece cada fase numa sessão nova. O estado está nos arquivos, não na conversa.

## 3. Quando desconfiar de um número

```text
/conferir P(X > 3), X ~ t(7)
```

## 4. Quando a tela não agradar

```text
Use o agente interface. Na tela [qual], o problema é [o que você viu]. Esperava [o quê]. Mude só isso, não altere o núcleo, e me mostre uma captura de antes e depois.
```

## 5. Revisão final, antes de publicar

```text
Use o agente fiscal no projeto inteiro, não só na última fase. Trate como se você nunca tivesse visto este código. Quero os defeitos em ordem de gravidade, cada um com o jeito de reproduzir, e a lista do que continua sem prova.
```
