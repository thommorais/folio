#!/usr/bin/env bash
set -euo pipefail

command -v claude >/dev/null || { echo "claude is not on PATH" >&2; exit 2; }
repo_root=$(cd "$(dirname "$0")/.." && pwd)
folio=${FOLIO_BIN:-$repo_root/target/release/folio}
[ -x "$folio" ] || { echo "no folio binary at $folio; build it or set FOLIO_BIN" >&2; exit 2; }

temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT
marker="folio-smoke-$$-$RANDOM"
unset FOLIO_ROOT FOLIO_PROJECT FOLIO_TICKET FOLIO_CAPTURE FOLIO_HOOKS

git init -q "$temp/repo"
cd "$temp/repo"
"$folio" init --path "$temp/workspace" --project smoke --agent claude --hooks >/dev/null
"$folio" --root "$temp/workspace" ticket create Smoke -p smoke >/dev/null
FOLIO_TICKET=smoke claude -p "Reply with exactly this text and nothing else: $marker" \
  --model haiku --max-budget-usd 0.5 </dev/null >/dev/null

"$folio" --root "$temp/workspace" search "$marker" -p smoke | grep -q "$marker" ||
  { echo "FAIL: the marker is not searchable" >&2; exit 1; }
"$folio" --root "$temp/workspace" session list -p smoke --json | grep -q '"capture": "live"' ||
  { echo "FAIL: no live session was captured" >&2; exit 1; }
echo "ok: captured and searchable"
