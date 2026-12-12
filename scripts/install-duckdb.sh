#!/usr/bin/env bash
# Instala la libduckdb que exige crates/noctra-duckdb/duckdb-lib-version.
# Uso: scripts/install-duckdb.sh [destino]   (por defecto /opt/duckdb)
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(tr -d '[:space:]' < "$root/crates/noctra-duckdb/duckdb-lib-version")"
dest="${1:-/opt/duckdb}"

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64)  platform=linux-amd64 ;;
    Linux-aarch64) platform=linux-arm64 ;;
    Darwin-*)      platform=osx-universal ;;
    *) echo "install-duckdb: plataforma no soportada: $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

url="https://github.com/duckdb/duckdb/releases/download/$version/duckdb-shared-libs-$platform.tar.gz"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "Descargando $url"
curl -fsSL -o "$tmp/duckdb.tar.gz" "$url"
mkdir -p "$dest"
tar -xzf "$tmp/duckdb.tar.gz" -C "$dest"
echo "libduckdb $version instalada en $dest"

if [ -n "${GITHUB_ENV:-}" ]; then
    {
        echo "DUCKDB_LIB_DIR=$dest"
        echo "DUCKDB_INCLUDE_DIR=$dest"
        echo "LD_LIBRARY_PATH=$dest${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        echo "DYLD_LIBRARY_PATH=$dest${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
    } >> "$GITHUB_ENV"
fi
