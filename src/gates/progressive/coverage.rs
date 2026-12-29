//! A rename carries a measurement obligation, never a debt allowance.
use crate::util::OfflineGit;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Default)]
pub(super) struct Changes(BTreeMap<String, Option<String>>);

const INVALID: &str = "Cannot verify file changes for progressive health.";

impl Changes {
    pub(super) fn read(root: &Path, base: &str, head: &str) -> Result<Self, String> {
        let out = revisions(root, base, head)?;
        parse(&out)
    }

    fn expected<'a>(&'a self, path: &'a String) -> Option<&'a String> {
        self.0.get(path).map_or(Some(path), Option::as_ref)
    }

    pub(super) fn require<T>(
        &self,
        metric: &str,
        old: &BTreeMap<String, T>,
        new: &BTreeMap<String, T>,
    ) -> Result<(), String> {
        let expected = old.keys().filter_map(|path| self.expected(path));
        let mut gaps = expected.filter(|path| !new.contains_key(*path));
        let Some(missing) = gaps.next() else {
            return Ok(());
        };
        let count = gaps.count() + 1;
        Err(format!(
            "Missing {metric} measurement for {missing:?} ({count} missing in total). Check Kimün exclusions and file classification."
        ))
    }
}

fn revisions(root: &Path, base: &str, head: &str) -> Result<String, String> {
    let git = OfflineGit::new(root).map_err(|error| format!("{INVALID} {error}"))?;
    let args = [
        "diff",
        "--no-ext-diff",
        "--no-textconv",
        "--name-status",
        "-z",
        "--find-renames=50%",
        "-l1000",
        "--diff-filter=DR",
        base,
        head,
        "--",
    ];
    let out = git.output(&args);
    if !out.ok() {
        return Err(format!(
            "{INVALID} Fetch both revisions with complete history and blobs."
        ));
    }
    Ok(out.text)
}

fn parse(text: &str) -> Result<Changes, String> {
    if !text.is_empty() && !text.ends_with('\0') {
        return Err(INVALID.into());
    }
    let mut changes = Changes::default();
    let mut fields = text.split_terminator('\0');
    while let Some(status) = fields.next() {
        let path = next_path(&mut fields)?;
        let target = destination(status, &mut fields)?;
        changes.0.insert(path, target);
    }
    Ok(changes)
}

fn next_path<'a>(fields: &mut impl Iterator<Item = &'a str>) -> Result<String, String> {
    let value = fields.next().filter(|p| !p.is_empty()).ok_or(INVALID)?;
    Ok(value.to_owned())
}

fn destination<'a>(
    status: &str,
    fields: &mut impl Iterator<Item = &'a str>,
) -> Result<Option<String>, String> {
    match status {
        "D" => Ok(None),
        s if rename(s) => next_path(fields).map(Some),
        _ => Err(INVALID.into()),
    }
}

fn rename(status: &str) -> bool {
    matches!(
        status.strip_prefix('R').and_then(|n| n.parse::<u8>().ok()),
        Some(50..=100)
    )
}

#[cfg(test)]
#[path = "coverage_test.rs"]
mod tests;
