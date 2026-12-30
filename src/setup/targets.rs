//! Static setup evidence. Never run a checkout command to choose a language package.
use super::catalog::{Tool, linter_for};
use crate::{config, util::git_output};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
mod scope;
use scope::Scope;

fn language(path: &Path) -> Option<&'static str> {
    if path.file_name()?.to_str()?.starts_with("Dockerfile") {
        return Some("Dockerfile");
    }
    Some(match path.extension()?.to_str()? {
        "py" => "Python",
        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "css" => "JavaScript",
        "json" | "jsonc" => "JSON",
        "sh" | "bash" => "Shell",
        "rb" => "Ruby",
        "yml" | "yaml" if path.parent()? == Path::new(".github/workflows") => "Workflow",
        _ => return None,
    })
}

fn eligible(root: &Path, path: &Path) -> bool {
    let excluded = ["node_modules", "vendor", ".venv", "target"];
    let ignored = path
        .iter()
        .any(|part| excluded.iter().any(|name| part == *name));
    !ignored
        && !path
            .ancestors()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .any(|p| root.join(p).is_symlink())
        && root.join(path).is_file()
}

fn files(root: &Path) -> Result<BTreeSet<String>, ()> {
    let list = git_output(
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
        root,
        60,
    );
    if !list.ok() || list.text.contains(char::REPLACEMENT_CHARACTER) {
        return Err(());
    }
    Ok(list.text.split_terminator('\0').map(String::from).collect())
}

pub(super) struct Plan {
    pub tools: Vec<Tool>,
    pub incomplete: bool,
}

pub(super) fn plan(root: &Path) -> Result<Plan, ()> {
    let cfg = scope::settings(root)?;
    let paths = files(root)?;
    let scopes: BTreeSet<_> = paths
        .iter()
        .filter_map(|file| target(root, Path::new(file)))
        .collect();
    let mut selected = BTreeMap::new();
    let mut incomplete = false;
    for (dir, kind) in scopes {
        match Scope::read(root, dir, kind) {
            Ok(scope) => scope.select(&cfg, kind, &mut selected),
            Err(()) => incomplete = true,
        }
    }
    Ok(Plan {
        tools: selected.into_values().collect(),
        incomplete,
    })
}

fn target<'a>(root: &Path, path: &'a Path) -> Option<(&'a Path, &'static str)> {
    let kind = language(path)?;
    eligible(root, path).then_some((path.parent()?, kind))
}
