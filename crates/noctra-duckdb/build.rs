use std::env;
use std::fs;
use std::path::PathBuf;

/// Versión de libduckdb que espera el crate `duckdb` fijado en Cargo.toml.
const EXPECTED_VERSION: &str = include_str!("duckdb-lib-version");

const FALLBACK_DIRS: &[&str] = &["/opt/duckdb", "/usr/local/lib", "/usr/lib"];

fn main() {
    println!("cargo:rerun-if-env-changed=DUCKDB_LIB_DIR");
    println!("cargo:rerun-if-changed=duckdb-lib-version");

    let expected = EXPECTED_VERSION.trim();
    let lib_file = match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => "libduckdb.dylib",
        Ok("windows") => "duckdb.dll",
        _ => "libduckdb.so",
    };
    let dirs: Vec<PathBuf> = match env::var("DUCKDB_LIB_DIR") {
        Ok(dir) => vec![PathBuf::from(dir)],
        Err(_) => FALLBACK_DIRS.iter().map(PathBuf::from).collect(),
    };

    let Some(lib_path) = dirs.iter().map(|d| d.join(lib_file)).find(|p| p.exists()) else {
        fail(&format!(
            "no se encontró {lib_file} {expected} en {}. Corré `./init.sh` para ver qué instalar.",
            dirs.iter()
                .map(|d| d.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    };
    println!("cargo:rerun-if-changed={}", lib_path.display());

    let bytes =
        fs::read(&lib_path).unwrap_or_else(|e| fail(&format!("{}: {e}", lib_path.display())));
    if !contains_version(&bytes, expected.as_bytes()) {
        fail(&format!(
            "{} no es libduckdb {expected} (la versión que exige el crate duckdb). Corré `./init.sh` para ver qué instalar.",
            lib_path.display()
        ));
    }

    println!(
        "cargo:rustc-link-search=native={}",
        lib_path.parent().unwrap().display()
    );
    println!("cargo:rustc-link-lib=duckdb");
}

/// `needle` seguido de algo que no sea dígito: `v2.0.1` no matchea `v2.0.10`.
fn contains_version(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len() + 1)
        .any(|w| w.starts_with(needle) && !w[needle.len()].is_ascii_digit())
}

fn fail(msg: &str) -> ! {
    println!("cargo::error={msg}");
    std::process::exit(0)
}
