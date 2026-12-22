#!/usr/bin/env bash
# Stop: não deixa encerrar com o núcleo quebrado. Insiste uma vez só, para não entrar em laço.
entrada=$(cat)
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
grep -q '"stop_hook_active": *true' <<<"$entrada" && exit 0
saida=$(./scripts/verificar.sh rapido 2>&1) && exit 0
echo "$saida" >&2
echo "Corrija antes de encerrar, ou diga claramente o que ficou quebrado e por quê." >&2
exit 2
