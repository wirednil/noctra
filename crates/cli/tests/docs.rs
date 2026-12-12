//! Checks sobre README.md y docs/*.md (docs/archive/ queda excluido).

use clap::error::ErrorKind;
use clap::Parser;
use noctra_cli::NoctraArgs;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn living_docs() -> Vec<PathBuf> {
    let root = repo_root();
    let mut docs = vec![root.join("README.md")];
    let mut in_docs: Vec<PathBuf> = fs::read_dir(root.join("docs"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    in_docs.sort();
    docs.extend(in_docs);
    docs
}

fn rel(path: &Path) -> String {
    let root = fs::canonicalize(repo_root()).unwrap();
    let path = fs::canonicalize(path).unwrap();
    path.strip_prefix(&root).unwrap().display().to_string()
}

/// Slug de ancla al estilo GitHub.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

fn anchors(text: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code || !line.starts_with('#') {
            continue;
        }
        let base = slug(line.trim_start_matches('#'));
        let mut candidate = base.clone();
        let mut n = 0;
        while set.contains(&candidate) {
            n += 1;
            candidate = format!("{}-{}", base, n);
        }
        set.insert(candidate);
    }
    set
}

/// Targets de links `[texto](target)` fuera de bloques de código.
fn link_targets(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut in_code = false;
    for (i, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let mut rest = line;
        while let Some(pos) = rest.find("](") {
            rest = &rest[pos + 2..];
            if let Some(end) = rest.find(')') {
                out.push((i + 1, rest[..end].to_string()));
                rest = &rest[end..];
            }
        }
    }
    out
}

#[test]
fn internal_links_resolve() {
    let mut errors = Vec::new();
    for doc in living_docs() {
        let text = fs::read_to_string(&doc).unwrap();
        for (line, target) in link_targets(&text) {
            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let (file, anchor) = match target.split_once('#') {
                Some((f, a)) => (f, Some(a)),
                None => (target.as_str(), None),
            };
            let resolved = if file.is_empty() {
                doc.clone()
            } else {
                doc.parent().unwrap().join(file)
            };
            if !resolved.exists() {
                errors.push(format!(
                    "{}:{}: link `{}` apunta a un archivo inexistente (las rutas son relativas al .md que linkea)",
                    rel(&doc), line, target
                ));
                continue;
            }
            if let Some(anchor) = anchor {
                if resolved.extension().is_some_and(|e| e == "md") {
                    let target_text = fs::read_to_string(&resolved).unwrap();
                    if !anchors(&target_text).contains(anchor) {
                        errors.push(format!(
                            "{}:{}: link `{}`: el ancla `#{}` no coincide con ningún encabezado",
                            rel(&doc),
                            line,
                            target,
                            anchor
                        ));
                    }
                }
            }
        }
    }
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}

/// Divide una línea de shell en palabras respetando comillas simples y dobles.
/// Devuelve None si queda una comilla abierta.
fn shell_words(line: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut has_word = false;
    let mut quote: Option<char> = None;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                has_word = true;
            }
            None if c.is_whitespace() => {
                if has_word {
                    words.push(std::mem::take(&mut cur));
                    has_word = false;
                }
            }
            None => {
                cur.push(c);
                has_word = true;
            }
        }
    }
    if quote.is_some() {
        return None;
    }
    if has_word {
        words.push(cur);
    }
    Some(words)
}

fn is_noctra_binary(word: &str) -> bool {
    word == "noctra" || (word.starts_with("./target/") && word.ends_with("/noctra"))
}

/// Comandos `noctra ...` dentro de bloques ```bash/sh/shell/console o sin lenguaje.
/// Se saltean los bloques cuyo info string contiene `planned`.
fn cli_examples(text: &str) -> Vec<(usize, Vec<String>)> {
    let mut out = Vec::new();
    let mut in_block = false;
    let mut checked = false;
    let mut pending: Option<(usize, String)> = None;
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if !in_block {
                let info = trimmed.trim_start_matches('`').trim();
                let lang = info.split_whitespace().next().unwrap_or("");
                checked = matches!(lang, "" | "bash" | "sh" | "shell" | "console")
                    && !info.split_whitespace().any(|w| w == "planned");
            }
            in_block = !in_block;
            pending = None;
            continue;
        }
        if !in_block || !checked {
            continue;
        }
        let (start, mut joined) = match pending.take() {
            Some((start, prev)) => (start, format!("{}\n{}", prev, line)),
            None => (i + 1, line.to_string()),
        };
        if joined.ends_with('\\') {
            joined.pop();
            pending = Some((start, joined));
            continue;
        }
        let words = match shell_words(&joined) {
            Some(w) => w,
            None => {
                pending = Some((start, joined));
                continue;
            }
        };
        let Some(pos) = words.iter().position(|w| is_noctra_binary(w)) else {
            continue;
        };
        // Sólo comandos ejecutados: lo previo al binario debe ser prompt, `if !` o VAR=valor.
        let prefix_ok = words[..pos]
            .iter()
            .all(|w| w == "$" || w == "if" || w == "!" || w.contains('='));
        if !prefix_ok {
            continue;
        }
        let mut argv = Vec::new();
        for w in &words[pos..] {
            if w.starts_with('#')
                || w.starts_with('|')
                || w.starts_with('>')
                || w.starts_with("2>")
                || w == "&&"
                || w == ";"
                || w == "then"
            {
                break;
            }
            argv.push(w.trim_end_matches(';').to_string());
        }
        // Sinopsis con placeholders (`<FILE>`, `[opciones]`) no son ejecutables.
        if argv
            .iter()
            .any(|w| w.starts_with('<') || w.starts_with('['))
        {
            continue;
        }
        argv[0] = "noctra".to_string();
        out.push((start, argv));
    }
    out
}

#[test]
fn cli_examples_parse() {
    let mut errors = Vec::new();
    let mut count = 0;
    for doc in living_docs() {
        let text = fs::read_to_string(&doc).unwrap();
        for (line, argv) in cli_examples(&text) {
            count += 1;
            if let Err(e) = NoctraArgs::try_parse_from(&argv) {
                if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) {
                    continue;
                }
                let first = e.to_string().lines().next().unwrap_or("").to_string();
                errors.push(format!(
                    "{}:{}: `{}` → {}\n    Corregí el ejemplo según crates/cli/src/cli.rs, o marcá el bloque como ```bash planned si documenta algo no implementado.",
                    rel(&doc),
                    line,
                    argv.join(" "),
                    first
                ));
            }
        }
    }
    assert!(
        count > 0,
        "no se encontró ningún ejemplo de CLI: el extractor está roto"
    );
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}

/// El repositorio es github.com/wirednil/noctra; los links al org viejo
/// (`github.com/noctra/noctra`) daban 404.
const REPO_URL: &str = "github.com/wirednil/noctra";

#[test]
fn repo_urls_point_to_the_real_repo() {
    let mut errors = Vec::new();
    for doc in living_docs() {
        let text = fs::read_to_string(&doc).unwrap();
        for (i, line) in text.lines().enumerate() {
            let mut rest = line;
            while let Some(pos) = rest.find("github.com/") {
                let url = &rest[pos..];
                let end = url
                    .find(|c: char| c.is_whitespace() || matches!(c, ')' | '>' | '`' | '"'))
                    .unwrap_or(url.len());
                let url = &url[..end];
                let repo: Vec<&str> = url.splitn(4, '/').take(3).collect();
                if repo.len() == 3 && repo[2].trim_end_matches(".git") == "noctra" {
                    let base = format!("{}/{}/noctra", repo[0], repo[1]);
                    if base != REPO_URL {
                        errors.push(format!(
                            "{}:{}: `{}` → el repo es {}",
                            rel(&doc),
                            i + 1,
                            url,
                            REPO_URL
                        ));
                    }
                }
                rest = &rest[pos + end..];
            }
        }
    }
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}
