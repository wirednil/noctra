# noctra

Antes de compilar: `./init.sh`. Si falla, instalá lo que indica.

| Regla | La hace cumplir |
|-------|-----------------|
| Hay libduckdb de la versión que exige el crate `duckdb` | `crates/noctra-duckdb/build.rs` (en cada build) y `./init.sh` (local y CI) |
| Están rustfmt, clippy, cc y libduckdb en el loader path | `./init.sh` |
| `duckdb` se enlaza dinámico, nunca con `bundled` | `crates/cli/tests/workspace_rules.rs` |
| Los links internos de `README.md` y `docs/*.md` resuelven | `crates/cli/tests/docs.rs` |
| Los ejemplos `noctra …` de los docs parsean con el CLI real (` ```bash planned ` para lo no implementado) | `crates/cli/tests/docs.rs` |
| Los commits siguen Conventional Commits | `scripts/check-commits.sh` (job `commits` del CI) |
| Formato y lints | `cargo fmt --check`, `cargo clippy -D warnings` (CI) |

Los planes y reportes de milestones terminados van a `docs/archive/`, que los checks no revisan.
