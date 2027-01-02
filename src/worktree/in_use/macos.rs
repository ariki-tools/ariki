//! macOS has no `/proc`: `lsof` tells the current directory of every process.

use super::Process;

/// One process of `lsof -Fpcn`: its pid, then a line per field (`c` command, `n` path).
fn parse_record(record: &str) -> Option<Process> {
    let field = |key: char| record.lines().find_map(|l| l.strip_prefix(key));
    Some(Process {
        pid: record.lines().next()?.parse().ok()?,
        name: field('c')?.into(),
        cwd: field('n')?.into(),
    })
}

pub(super) fn parse(text: &str) -> Vec<Process> {
    let records = text.strip_prefix('p').unwrap_or(text).split("\np");
    records.filter_map(parse_record).collect()
}

#[cfg(target_os = "macos")]
pub(super) fn running() -> Vec<Process> {
    let argv = ["/usr/sbin/lsof", "-w", "-d", "cwd", "-Fpcn"];
    parse(&crate::util::run(&argv, std::path::Path::new("/"), 30).text)
}
