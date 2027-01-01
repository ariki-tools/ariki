//! Accept a batch atomically. A corrupt stream cannot establish a count.
use crate::graph::Scan;
use crate::util::run_data;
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
    super::stream::parse(&out.text, files)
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
