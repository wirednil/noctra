#!/usr/bin/env bash
# Verifica que los commits de <rango> sigan Conventional Commits.
# Uso: scripts/check-commits.sh [rango]   (por defecto origin/main..HEAD)
set -euo pipefail

range="${1:-origin/main..HEAD}"
pattern='^(feat|fix|docs|test|refactor|perf|chore|ci|style|build)(\([a-z0-9_-]+\))?!?: .+'

log=$(git log --no-merges --format='%h %s' "$range")
bad=$(printf '%s\n' "$log" | grep -vE "^[0-9a-f]+ ${pattern#^}" | grep -v '^$' || true)
if [ -n "$bad" ]; then
    echo "Commits fuera de Conventional Commits (<tipo>[(scope)][!]: <descripción>):" >&2
    echo "  tipos: feat fix docs test refactor perf chore ci style build" >&2
    echo "$bad" | sed 's/^/  /' >&2
    exit 1
fi
