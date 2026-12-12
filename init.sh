#!/usr/bin/env bash
# Preflight: configura git blame y verifica que el entorno puede compilar,
# testear y lintear noctra.
# Reporta todo lo que falta y sale con 1 si falta algo.

# Cargado con `source`, el `exit` cerraría la terminal y `set -u` quedaría en la sesión.
if (return 0 2>/dev/null); then
    echo "init.sh se ejecuta, no se carga: corré ./init.sh (las variables de DuckDB: source duckdb.env)" >&2
    return 1
fi

set -uo pipefail

root="$(cd "$(dirname "$0")" && pwd)"
version="$(tr -d '[:space:]' < "$root/crates/noctra-duckdb/duckdb-lib-version")"
missing=0

# Setup (idempotente): git blame saltea los commits de solo formato.
if git -C "$root" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    git -C "$root" config --local blame.ignoreRevsFile .git-blame-ignore-revs
    # Líneas que git no puede reasignar (en blanco, llaves que agregó rustfmt) salen con `*`.
    git -C "$root" config --local blame.markUnblamableLines true
fi

fail() {
    echo "✗ $1" >&2
    echo "  → $2" >&2
    missing=1
}

need_cmd() {
    command -v "$1" >/dev/null 2>&1 || fail "falta \`$1\`" "$2"
}

need_cmd cargo "instalá Rust: https://rustup.rs (o el paquete cargo de tu distro)"
need_cmd rustc "instalá Rust: https://rustup.rs (o el paquete rustc de tu distro)"
need_cmd cc    "instalá un compilador C (Debian/Ubuntu: sudo apt install build-essential)"

if command -v cargo >/dev/null 2>&1; then
    cargo fmt --version >/dev/null 2>&1 \
        || fail "falta rustfmt (cargo fmt)" "rustup component add rustfmt  |  sudo apt install rustfmt"
    cargo clippy --version >/dev/null 2>&1 \
        || fail "falta clippy (cargo clippy)" "rustup component add clippy  |  sudo apt install rust-clippy"
fi

case "$(uname -s)" in
    Darwin) lib_file=libduckdb.dylib; loader_var=DYLD_LIBRARY_PATH ;;
    *)      lib_file=libduckdb.so;    loader_var=LD_LIBRARY_PATH ;;
esac
lib_dir="${DUCKDB_LIB_DIR:-/opt/duckdb}"
lib="$lib_dir/$lib_file"
install_hint="sudo install -d -o \"\$USER\" $lib_dir && scripts/install-duckdb.sh $lib_dir && source duckdb.env"

if [ ! -f "$lib" ]; then
    fail "no existe $lib (libduckdb $version)" "$install_hint"
elif ! grep -aqE "${version//./\\.}([^0-9]|\$)" "$lib"; then
    fail "$lib no es libduckdb $version" "$install_hint"
else
    loader_path="${!loader_var:-}"
    case ":$loader_path:" in
        *":$lib_dir:"*) ;;
        *)
            if ! { command -v ldconfig >/dev/null 2>&1 && ldconfig -p 2>/dev/null | grep -q "$lib"; }; then
                fail "$lib_dir no está en $loader_var: los binarios de test no van a cargar libduckdb" \
                     "source duckdb.env  (o export $loader_var=$lib_dir:\$$loader_var)"
            fi
            ;;
    esac
fi

if [ "$missing" -ne 0 ]; then
    echo "init.sh: el entorno no está listo; instalá lo indicado arriba y volvé a correr ./init.sh" >&2
    exit 1
fi
echo "init.sh: entorno OK (libduckdb $version en $lib_dir)"
