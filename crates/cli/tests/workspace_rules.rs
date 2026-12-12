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

/// Los lints del workspace (`#[expect]` con reason, nunca `#[allow]`) solo
/// aplican a los crates que los heredan con `[lints] workspace = true`.
#[test]
fn members_inherit_workspace_lints() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workspace = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let members: Vec<&str> = workspace
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("\"crates/"))
        .map(|l| l.trim_end_matches(',').trim_matches('"'))
        .collect();
    assert!(
        !members.is_empty(),
        "no se encontraron members en Cargo.toml"
    );

    let missing: Vec<&str> = members
        .iter()
        .copied()
        .filter(|m| {
            let manifest = fs::read_to_string(root.join(m).join("Cargo.toml")).unwrap();
            !manifest.contains("[lints]\nworkspace = true")
        })
        .collect();
    assert!(
        missing.is_empty(),
        "estos crates no heredan los lints del workspace; agregá `[lints]\\nworkspace = true` a su Cargo.toml: {missing:?}"
    );
}

/// README.md remite a `description` y `license` de cada crate en vez de
/// listarlos; un member sin esos campos deja la referencia sin respaldo.
#[test]
fn members_declare_description_and_license() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let workspace = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let mut errors = Vec::new();
    for member in workspace
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("\"crates/"))
        .map(|l| l.trim_end_matches(',').trim_matches('"'))
    {
        let manifest = fs::read_to_string(root.join(member).join("Cargo.toml")).unwrap();
        let package = manifest.split("\n[").next().unwrap_or("");
        let has = |key: &str| {
            package
                .lines()
                .any(|l| l.split('=').next().unwrap_or("").trim() == key)
        };
        if !has("description") {
            errors.push(format!(
                "{member}/Cargo.toml: falta `description` en [package]"
            ));
        }
        if !package
            .lines()
            .any(|l| l.trim() == r#"license = "MIT OR Apache-2.0""#)
        {
            errors.push(format!(
                "{member}/Cargo.toml: falta `license = \"MIT OR Apache-2.0\"` en [package] (README.md declara esa licencia)"
            ));
        }
    }
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}
