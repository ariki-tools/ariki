//! Accept a batch atomically. A corrupt stream cannot establish a count.
use crate::graph::{Scan, hit};
use crate::util::run_data;
use serde_json::Value;
use std::path::Path;

pub(super) fn read(root: &Path, files: &[String], rules: &str) -> Option<Scan> {
    if !files.iter().all(|file| readable(&root.join(file))) {
        return None;
    }
    let mut args = vec![
        "ast-grep",
        "scan",
        "--json=stream",
        "--inline-rules",
        rules,
        "--",
    ];
    args.extend(files.iter().map(String::as_str));
    let out = run_data(&args, root, None, 30);
    if !out.ok() {
        return None;
    }
    let mut scan = Scan::default();
    for line in out.text.lines() {
        let row: Value = serde_json::from_str(line).ok()?;
        validate(&row, files)?;
        scan.add(hit::parse(&row)?);
    }
    Some(scan)
}

fn position(row: &Value, field: &str) -> Option<usize> {
    let n = row["range"][field]["line"].as_u64()?;
    usize::try_from(n).ok()?.checked_add(1)
}

fn validate(row: &Value, files: &[String]) -> Option<()> {
    let file = row["file"].as_str()?;
    let name = row["metaVariables"]["single"]["N"]["text"].as_str()?;
    if name.is_empty() || !files.iter().any(|path| path == file) {
        return None;
    }
    let start = position(row, "start")?;
    if row["ruleId"] == "def" && position(row, "end")? < start {
        return None;
    }
    Some(())
}

// ast-grep can silently skip invalid UTF-8 with a successful exit status.
fn readable(path: &Path) -> bool {
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::OpenOptionsExt;
    let Ok(file) = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
    else {
        return false;
    };
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return false;
    }
    BufReader::new(file)
        .lines()
        .all(|line| line.is_ok_and(|text| !text.contains('\0')))
}
