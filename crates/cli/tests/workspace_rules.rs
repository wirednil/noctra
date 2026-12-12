//! Reglas de configuración del workspace.

use std::fs;
use std::path::Path;

/// Los crates enlazan la libduckdb precompilada (ver docs/DUCKDB_SETUP.md).
/// La feature `bundled` recompila DuckDB desde fuente en cada build limpio, y
/// `workspace = true` la hereda del `[workspace.dependencies]` raíz.
#[test]
fn duckdb_is_not_bundled() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut errors = Vec::new();
    for entry in fs::read_dir(&crates).unwrap() {
        let manifest = entry.unwrap().path().join("Cargo.toml");
        let Ok(text) = fs::read_to_string(&manifest) else {
            continue;
        };
        for (i, line) in text.lines().enumerate() {
            let key = line.split('=').next().unwrap_or("").trim();
            if key != "duckdb" {
                continue;
            }
            if line.contains("bundled") || line.contains("workspace") {
                errors.push(format!(
                    "{}:{}: `{}` → declará duckdb como en crates/noctra-duckdb/Cargo.toml (default-features = false) y corré ./init.sh para instalar libduckdb",
                    manifest.display(),
                    i + 1,
                    line.trim()
                ));
            }
        }
    }
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}
