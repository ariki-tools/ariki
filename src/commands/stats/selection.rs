//! Validate every checkout before opening the database.
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::Path;

fn parse_checkout(input: &std::ffi::OsStr) -> Result<(String, String), String> {
    let (alias, path) = input
        .to_str()
        .and_then(|value| value.split_once('='))
        .ok_or("Use --checkout LABEL=PATH with a UTF-8 checkout root.")?;
    if !valid_alias(alias) {
        return Err(
            "Use a public label of 1–32 ASCII letters, digits, _ or -, starting with a letter."
                .into(),
        );
    }
    let root =
        verified_root(path).ok_or("Use an existing Git worktree root for each --checkout.")?;
    Ok((alias.to_owned(), root))
}

fn valid_alias(alias: &str) -> bool {
    alias.len() <= 32
        && alias
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphabetic)
        && alias
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

fn verified_root(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    let absolute = Path::new(path).canonicalize().ok()?;
    let root = ariki::util::repo_root(&absolute)?;
    if root != absolute {
        return None;
    }
    root.into_os_string().into_string().ok()
}

pub(super) fn selected(inputs: &[OsString]) -> Result<Vec<(String, String)>, String> {
    let mut roots = Vec::with_capacity(inputs.len());
    for (index, input) in inputs.iter().enumerate() {
        let (label, path) =
            parse_checkout(input).map_err(|err| format!("Checkout {}. {err}", index + 1))?;
        roots.push((label, path));
    }
    require_unique(&roots)?;
    Ok(roots)
}

fn require_unique(roots: &[(String, String)]) -> Result<(), String> {
    let mut labels = HashSet::new();
    let mut paths = HashSet::new();
    for (label, path) in roots {
        if !labels.insert(label) || !paths.insert(path) {
            return Err("Use each checkout root and label only once.".into());
        }
    }
    Ok(())
}
