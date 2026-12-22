#!/usr/bin/env bash
# Harness. Uso: ./scripts/verificar.sh [rapido] [fase]
# rapido: só o núcleo. fase: usa a referência até ela, sem mudar o arquivo FASE.
# Sem argumento: tudo, inclusive a janela.
set -uo pipefail
cd "$(dirname "$0")/.."
modo=completo
for a in "$@"; do case $a in
  rapido) modo=rapido ;;
  [1-7]) export CALC_FASE=$a ;;
  *) echo "argumento desconhecido: $a"; exit 2 ;;
esac; done
ok=1
etapa() {
  local nome=$1; shift
  local saida
  if saida=$("$@" 2>&1); then echo "ok      $nome"
  else echo "FALHOU  $nome"; echo "$saida" | grep -vE '^\s*(Compiling|Checking|Finished|Running|Blocking)' | tail -n 60; ok=0; fi
}
referencia_intacta() { (cd referencia && sha256sum --quiet -c SHA256SUMS); }
nucleo_sem_dependencias() {
  local n; n=$(cargo tree -p nucleo --edges normal,build --prefix none | sort -u | wc -l)
  [ "$n" -eq 1 ] || { echo "nucleo tem dependências:"; cargo tree -p nucleo --edges normal,build; return 1; }
}
echo "fase ${CALC_FASE:-$(cat FASE)}"
etapa "referência intacta" referencia_intacta
etapa "núcleo sem dependências" nucleo_sem_dependencias
etapa "formatação" cargo fmt --all --check
if [ "$modo" = rapido ]; then
  etapa "clippy (núcleo)" cargo clippy -q -p nucleo --all-targets -- -D warnings
  etapa "testes (núcleo)" cargo test -q -p nucleo
else
  etapa "clippy" cargo clippy -q --workspace --all-targets -- -D warnings
  etapa "testes" cargo test -q --workspace
  etapa "compilação" cargo build -q --workspace
fi
[ $ok -eq 1 ] && echo "tudo certo" || { echo "há falhas"; exit 1; }
