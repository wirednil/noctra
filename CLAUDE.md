# noctra

Antes de compilar: `./init.sh`. Si falla, instalá lo que indica.

| Regla | Evidencia | La hace cumplir |
|-------|-----------|-----------------|
| Hay libduckdb de la versión que exige el crate `duckdb` | Builds que fallaban recién al enlazar con `cannot find -lduckdb` | `crates/noctra-duckdb/build.rs` (en cada build) y `./init.sh` (local y CI) |
| Están rustfmt, clippy, cc y libduckdb en el loader path | Checks de CI que no se podían correr en local | `./init.sh` |
| `duckdb` se enlaza dinámico, nunca con `bundled` | Decisión de tiempo de build (docs/DUCKDB_SETUP.md) | `crates/cli/tests/workspace_rules.rs` |
| Los links internos de `README.md` y `docs/*.md` resuelven | 23 links rotos en la auditoría de docs | `crates/cli/tests/docs.rs` |
| Los ejemplos `noctra …` de los docs parsean con el CLI real (` ```bash planned ` para lo no implementado) | Flags documentados que el CLI no tenía (`-b`, `-c`, `--engine`) | `crates/cli/tests/docs.rs` |
| Los commits siguen Conventional Commits | Historial con mensajes sin tipo | `scripts/check-commits.sh` (job `commits` del CI) |
| Formato y lints | — | `cargo fmt --check`, `cargo clippy -D warnings` (CI) |
| Todo archivo de texto va con LF | `cargo fmt` pasaba archivos CRLF a LF y cada reformateo arrastraba diffs de archivo entero (4 veces en una sesión) | `.gitattributes` (`* text=auto eol=lf`): git convierte a LF al hacer `add`, así que un CRLF no puede llegar a un commit |
| Excepciones a lints con `#[expect(lint, reason = "…")]`, nunca `#[allow]` | 13 `#[allow]` sin motivo; 3 ya no silenciaban nada | `[workspace.lints.clippy]` en `Cargo.toml` (`allow_attributes`, `allow_attributes_without_reason`): un `#[allow]` o un `expect` sin reason no pasa clippy, y un `expect` vencido tampoco |
| Todo crate del workspace hereda esos lints | Un crate sin `[lints] workspace = true` quedaría fuera de la regla | `crates/cli/tests/workspace_rules.rs` |
| Cada fix de bug trae un test que falla con el fix revertido | El test de regresión de `attach_and_open` pasaba sin el fix: no cubría `restore_attachments` | Review: revertí el fix, corré el test y mostrá que falla. Ningún check lo automatiza |

Los planes y reportes de milestones terminados van a `docs/archive/`, que los checks no revisan.
