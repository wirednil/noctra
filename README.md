# Noctra

Entorno SQL interactivo (REPL y TUI) con extensiones RQL/NQL, formularios declarativos FDL2 y ejecución batch.

## Build

```bash
git clone https://github.com/wirednil/noctra.git
cd noctra
./init.sh
cargo build --workspace
```

`./init.sh` verifica el toolchain y libduckdb, y dice qué instalar si falta algo. La versión mínima de Rust es el `rust-version` de [`Cargo.toml`](Cargo.toml).

## Uso

```bash
noctra --help
noctra tui
noctra batch examples/scripts/example.rql
noctra form exec examples/empleados.toml
```

## Crates

Los crates del workspace son los `members` de [`Cargo.toml`](Cargo.toml); el `description` de cada `Cargo.toml` dice qué hace.

## Documentación

- [Getting Started](docs/GETTING_STARTED.md)
- [Design](docs/DESIGN.md)
- [RQL Extensions](docs/RQL-EXTENSIONS.md)
- [NQL Specification](docs/NQL-SPEC.md)
- [FDL2 Specification](docs/FDL2-SPEC.md)
- [API Reference](docs/API-REFERENCE.md)
- [DuckDB Setup](docs/DUCKDB_SETUP.md)
- [Contributing](docs/CONTRIBUTING.md)

Los planes, reportes de estado y el changelog previo están en [docs/archive/](docs/archive/) y no describen el código actual.

## Licencia

MIT OR Apache-2.0, según el campo `license` de cada crate.

## Issues

https://github.com/wirednil/noctra/issues
