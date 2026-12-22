# Como começar

1. Instale o Rust 1.95 ou mais novo (`rustup update stable`), Python 3 e Git.
2. Na pasta: `chmod +x scripts/*.sh && git init && git add -A && git commit -m "Esqueleto e harness"`. O fiscal compara com esse commit.
3. Rode `./scripts/verificar.sh`. A primeira vez demora alguns minutos por causa da janela. Precisa terminar em "tudo certo".
4. Abra o Claude Code na pasta, aceite os hooks do projeto e cole o primeiro bloco do `PROMPT.md`.

Os scripts e hooks são para Linux e macOS (no macOS, instale o `coreutils` para ter o `sha256sum`). No Windows, use o WSL para desenvolver; o programa compila nos três.

Agentes gastam mais uso que uma sessão simples. Se apertar, peça "faça sem agentes, só com o fiscal no fim".
