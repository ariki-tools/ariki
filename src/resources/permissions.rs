//! Keep POSIX ownership decisions independent of path lookup.

use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;

pub(super) fn directory(meta: &Metadata, checkout: &Metadata, leaf: bool) -> bool {
    if !meta.is_dir() || identity(meta) == identity(checkout) {
        return false;
    }
    if leaf {
        return private(meta, 0o700);
    }
    trusted_parent(meta.uid(), meta.mode(), owner())
}

fn identity(meta: &Metadata) -> (u64, u64) {
    (meta.dev(), meta.ino())
}

pub(super) fn file(meta: &Metadata) -> bool {
    meta.is_file() && meta.nlink() == 1 && private(meta, 0o600)
}

fn private(meta: &Metadata, mode: u32) -> bool {
    user_only(meta.uid(), meta.mode(), owner(), mode)
}

fn owner() -> u32 {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() }
}

fn trusted_parent(uid: u32, mode: u32, user: u32) -> bool {
    // A root-owned sticky ancestor protects the next, separately checked entry.
    match uid {
        0 => mode & 0o022 == 0 || mode & 0o1000 != 0,
        _ => uid == user && mode & 0o022 == 0,
    }
}

fn user_only(uid: u32, bits: u32, user: u32, mode: u32) -> bool {
    uid == user && bits & 0o7777 == mode
}

#[cfg(test)]
#[path = "permissions_test.rs"]
mod tests;
