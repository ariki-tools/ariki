//! Git grep exits 1 for an empty selection. Other failures leave coverage unknown.
use crate::graph::rules;
use crate::util::run;
use std::path::Path;

pub(super) fn files(root: &Path, name: &str) -> Option<Vec<String>> {
    if !bare_name(name) {
        return None;
    }
    // --untracked alone can omit tracked files matched by a newer ignore rule.
    let mut files = search(root, name, false)?;
    files.extend(search(root, name, true)?);
    files.sort_unstable();
    files.dedup();
    Some(files)
}

// The AST rules capture only the method name, even for a qualified call.
fn bare_name(name: &str) -> bool {
    static SYMBOL: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^[_$\p{XID_Start}][_$\p{XID_Continue}]*[!?]?$").expect("symbol pattern")
    });
    SYMBOL.is_match(name)
}

fn search(root: &Path, name: &str, untracked: bool) -> Option<Vec<String>> {
    let mut args = vec![
        "git",
        "grep",
        "--no-recurse-submodules",
        "--no-color",
        "-lz",
        "-F",
    ];
    if untracked {
        args.push("--untracked");
    }
    args.extend(["-e", name, "--"]);
    let globs = rules::EXTS.map(|ext| format!("*.{ext}"));
    args.extend(globs.iter().map(String::as_str));
    // Git can exit 0 after skipping an unreadable file. Appended diagnostics
    // invalidate the final NUL, so they can never be accepted as paths.
    let out = run(&args, root, 60);
    match out.code {
        1 if out.text.is_empty() => Some(Vec::new()),
        0 => out.text.strip_suffix('\0')?.split('\0').map(path).collect(),
        _ => None,
    }
}

fn path(file: &str) -> Option<String> {
    use std::path::Component;
    let valid = Path::new(file)
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    (valid && rules::supported(file) && !file.contains(char::REPLACEMENT_CHARACTER))
        .then(|| file.to_owned())
}
