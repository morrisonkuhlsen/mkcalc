#!/usr/bin/env bash
# Conclui a próxima fase: exige harness completo e parecer do fiscal.
set -euo pipefail
cd "$(dirname "$0")/.."
proxima=$(( $(cat FASE) + 1 ))
[ "$proxima" -le 7 ] || { echo "Todas as fases já foram concluídas."; exit 1; }
parecer="docs/pareceres/fase-$proxima.md"
./scripts/verificar.sh "$proxima"
[ -f "$parecer" ] && [ "$(head -n 1 "$parecer")" = "Veredito: aprovado" ] || {
  echo "Falta $parecer com a primeira linha 'Veredito: aprovado'. Chame o agente fiscal."; exit 1; }
echo "$proxima" > FASE
echo "Fase $proxima concluída."
