#!/usr/bin/env python3
"""PreToolUse: impede editar o que define se o projeto está certo."""
import json, os, pathlib, sys

raiz = pathlib.Path(os.environ.get("CLAUDE_PROJECT_DIR", ".")).resolve()
alvo = json.load(sys.stdin).get("tool_input", {}).get("file_path", "")
if not alvo:
    sys.exit(0)
try:
    rel = (raiz / alvo).resolve().relative_to(raiz).as_posix()
except ValueError:
    sys.exit(0)
if rel.startswith("referencia/") or rel in {"FASE", "nucleo/tests/referencia.rs"}:
    print(f"{rel} é protegido. Se um valor parece errado, prove com uma segunda fonte e "
          "pergunte ao Dante. A FASE só muda por ./scripts/avancar.sh.", file=sys.stderr)
    sys.exit(2)
