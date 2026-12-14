//! The code graph, without an index: ast-grep reads functions and calls from the files git
//! says name them, in milliseconds, so the answer is never stale. Names are matched as
//! names: a name defined more than once is not followed.

mod altered;
mod base;
mod hit;
mod impact;
mod kimun;
mod report;
mod rules;
mod scan;

pub use altered::Kind;
pub use impact::Effect;
pub use report::{caller_line, describe};
pub use scan::{Caller, Scan, scan};

use crate::util::{changed_files, git, which};
use std::path::Path;

pub fn available() -> bool {
    which("ast-grep")
}

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

/// Readable files that mention any of `names` as a word, tracked or not.
pub(crate) fn mentioning(root: &Path, names: &[&str]) -> Vec<String> {
    let mut args = vec!["grep", "-l", "-w", "-F", "--untracked"];
    names.iter().for_each(|n| args.extend(["-e", n]));
    let globs = rules::EXTS.map(|e| format!("*.{e}"));
    args.push("--");
    args.extend(globs.iter().map(String::as_str));
    lines(&git(&args, root))
}

/// What the changes to `files` since `base` leave for callers to absorb: kimün's removed
/// functions where it tells them (its answer stands for the files it covers), name matching
/// for the rest.
pub fn impact(root: &Path, base: &str, files: &[String]) -> Vec<Effect> {
    let kimun = kimun::removed(root, base, files);
    let file_of = |e: &Effect| e.at.split(':').next().unwrap_or_default().to_string();
    let told = |e: &Effect| {
        let named = kimun.effects.iter().any(|k| k.name == e.name);
        e.kind == Kind::Removed && (named || kimun.covered.contains(&file_of(e)))
    };
    let mut effects = impact::by_name(root, base, files);
    effects.retain(|e| !told(e));
    effects.extend(kimun.effects);
    effects
}

/// Every call of `name` in the repository.
pub fn callers(root: &Path, name: &str) -> Vec<Caller> {
    scan(root, &mentioning(root, &[name])).callers(name)
}

/// Files changed since `base`, committed or not, untracked included; a renamed file under both
/// names, so what it lost is still compared.
pub fn changed_since(root: &Path, base: &str) -> Vec<String> {
    if base.starts_with('-') {
        return vec![];
    }
    let mut files = lines(&git(&["diff", "--name-only", "--no-renames", base], root));
    files.extend(changed_files(root));
    files.sort();
    files.dedup();
    files
}

#[cfg(test)]
#[path = "fixture_test.rs"]
pub(crate) mod fixture;

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
