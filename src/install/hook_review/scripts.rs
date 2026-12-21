//! Inspect only known Git event names. Never print command text or file contents.
use super::{Audit, Path};
use regex::Regex;
use std::{io, sync::LazyLock};
const EVENTS: &str = "applypatch-msg pre-applypatch post-applypatch pre-commit pre-merge-commit prepare-commit-msg commit-msg post-commit pre-rebase post-checkout post-merge pre-push pre-auto-gc post-rewrite sendemail-validate fsmonitor-watchman reference-transaction post-index-change pre-receive update proc-receive post-receive post-update push-to-checkout";

pub(super) fn transfer(text: &str) -> bool {
    static TOOL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(curl|wget|invoke-webrequest|invoke-restmethod|start-bitstransfer)\b")
            .unwrap()
    });
    TOOL.is_match(text)
}

fn classify(name: &str, text: &str, audit: &mut Audit) {
    if transfer(text) {
        audit.warn(format!("Git {name} references a download tool"));
    } else {
        audit.notes.push(format!("executable Git {name} present"));
    }
}

fn event(path: &Path, name: &str, audit: &mut Audit) {
    match super::read::script(path) {
        Ok(None) => (),
        Ok(Some(text)) => classify(name, &text, audit),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (),
        Err(_) => audit.warn(format!("cannot safely inspect Git {name}")),
    }
}

fn accessible(dir: &Path, audit: &mut Audit) -> bool {
    match dir.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Ok(meta) if meta.is_dir() => true,
        _ => {
            audit.warn("Git hook directory is linked or inaccessible");
            false
        }
    }
}

pub(super) fn check(dir: &Path, audit: &mut Audit) {
    if !accessible(dir, audit) {
        return;
    }
    for name in EVENTS.split_whitespace() {
        event(&dir.join(name), name, audit);
    }
}
