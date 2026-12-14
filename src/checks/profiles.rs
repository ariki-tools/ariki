//! Stack profiles: the tools a project chose for its stack (golangci-lint, squawk, zizmor,
//! typos), run on the touched files at edit and at commit, not only in the project's lint
//! before push. A tool runs only when the project chose it: its config file is there, or it
//! is pinned in mise (then it runs through `mise x`). It runs from the nearest directory
//! that anchors it (the Go module, the squawk config), so the project's settings apply.

use super::Findings;
use super::report::on_added;
use super::stacks::{PROFILES, Profile};
use super::tool::run_tool;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Where each chosen profile runs for a file, and what it is given there.
fn jobs<'a>(
    root: &'a Path,
    file: &'a str,
    skip: &'a BTreeSet<&str>,
) -> impl Iterator<Item = ((usize, PathBuf), String)> + 'a {
    let wanted = |(_, p): &(usize, &Profile)| !skip.contains(p.tool) && p.chosen(root, file);
    PROFILES
        .iter()
        .enumerate()
        .filter(wanted)
        .map(move |(i, p)| {
            let cwd = p.cwd(root, file);
            let arg = p.argument(root, &cwd, file);
            ((i, cwd), arg)
        })
}

/// Files grouped by the directory each profile runs from, one call per group.
fn groups(
    root: &Path,
    files: &[String],
    skip: &BTreeSet<&str>,
) -> BTreeMap<(usize, PathBuf), BTreeSet<String>> {
    let mut groups: BTreeMap<(usize, PathBuf), BTreeSet<String>> = BTreeMap::new();
    let existing = files.iter().filter(|f| root.join(f).is_file());
    for (key, arg) in existing.flat_map(|f| jobs(root, f, skip)) {
        groups.entry(key).or_default().insert(arg);
    }
    groups
}

/// The findings that land on lines the change adds; notes stay.
fn new_only(root: &Path, cwd: &Path, found: Findings) -> Findings {
    let problems = found.problems.iter().filter_map(|p| on_added(root, cwd, p));
    Findings {
        problems: problems.collect(),
        notes: found.notes,
    }
}

/// Run the profiles the project chose over the touched files. Tools in `skip` already run
/// elsewhere.
pub fn profiles(root: &Path, files: &[String], skip: &BTreeSet<&str>) -> Findings {
    let mut res = Findings::default();
    for ((i, cwd), args) in groups(root, files, skip) {
        let p = &PROFILES[i];
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let found = run_tool(root, &cwd, (p.tool, p.argv), &args);
        res.extend(if p.added_only {
            new_only(root, &cwd, found)
        } else {
            found
        });
    }
    res
}

#[cfg(test)]
#[path = "profiles_test.rs"]
mod tests;
