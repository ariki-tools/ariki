//! A rename carries a measurement obligation, never a debt allowance.
use crate::util::git_output;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Default)]
pub(super) struct Changes(BTreeMap<String, Option<String>>);

const INVALID: &str = "Cannot verify file changes for progressive health.";

impl Changes {
    pub(super) fn read(root: &Path, base: &str, head: &str) -> Result<Self, String> {
        let args = [
            "--no-lazy-fetch",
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
        let out = git_output(&args, root, 60);
        if !out.ok() {
            return Err(INVALID.into());
        }
        Self::parse(&out.text)
    }

    fn parse(text: &str) -> Result<Self, String> {
        let mut changes = Self::default();
        let mut fields = text.split_terminator('\0');
        while let Some(status) = fields.next() {
            let path = fields.next().ok_or(INVALID)?;
            let destination = destination(status, &mut fields)?;
            changes.0.insert(path.to_owned(), destination);
        }
        Ok(changes)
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
        let mut expected = old.keys().filter_map(|path| self.expected(path));
        let Some(missing) = expected.find(|path| !new.contains_key(*path)) else {
            return Ok(());
        };
        Err(format!(
            "Missing {metric} measurement for {missing:?}. Check Kimün exclusions and file classification."
        ))
    }
}

fn destination<'a>(
    status: &str,
    fields: &mut impl Iterator<Item = &'a str>,
) -> Result<Option<String>, String> {
    match status {
        "D" => Ok(None),
        s if s.starts_with('R') => Ok(Some(fields.next().ok_or(INVALID)?.to_owned())),
        _ => Err(INVALID.into()),
    }
}
