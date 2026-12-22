---
name: conferir
description: Confere se uma conta da calculadora está certa, por uma segunda via independente. Use quando o Dante desconfiar de um resultado.
argument-hint: "[conta, por exemplo: P(X > 3), X ~ t(7)]"
---
Conta a conferir: $ARGUMENTS

1. Obtenha o valor do núcleo com um teste ou exemplo temporário.
2. Calcule por outra via: R ou SciPy, se instalados; senão, `mpmath` ou conta exata com inteiros. Se nenhuma existir, diga isso em vez de confiar na memória.
3. Confira se as duas usam a mesma parametrização (veja as convenções no ESPEC). Muita divergência é só isso.
4. Mostre os dois valores, o erro relativo e a conclusão. Se o núcleo errou, escreva o teste que falha antes de corrigir.
