//! Open only regular files inside a checkout and detect replacements during a read.

use std::fs::{File, Metadata, OpenOptions};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path};

// A link anywhere in the checkout can point back into the tree about to disappear.
fn regular(root: &Path, relative: &Path) -> Option<Metadata> {
    let mut path = root.to_owned();
    for part in relative.components() {
        if !matches!(part, Component::Normal(_)) || !path.symlink_metadata().ok()?.is_dir() {
            return None;
        }
        path.push(part);
    }
    let info = path.symlink_metadata().ok()?;
    info.is_file().then_some(info)
}

fn identity(file: &Metadata) -> (u64, u64, u64, i64, i64) {
    (
        file.dev(),
        file.ino(),
        file.len(),
        file.ctime(),
        file.ctime_nsec(),
    )
}

pub(super) struct Candidate<'a> {
    root: &'a Path,
    relative: &'a Path,
    info: Metadata,
}

impl<'a> Candidate<'a> {
    pub(super) fn inspect(root: &'a Path, relative: &'a Path) -> Option<Self> {
        let info = regular(root, relative)?;
        Some(Self {
            root,
            relative,
            info,
        })
    }

    pub(super) fn size(&self) -> u64 {
        self.info.len()
    }

    pub(super) fn independent_of(&self, other: &Self) -> Option<bool> {
        let main = self.root.canonicalize().ok()?;
        let tree = other.root.canonicalize().ok()?;
        Some(!main.starts_with(tree))
    }

    pub(super) fn open(&self) -> Option<File> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
            .open(self.root.join(self.relative))
            .ok()?;
        (identity(&self.info) == identity(&file.metadata().ok()?)).then_some(file)
    }

    pub(super) fn unchanged(&self) -> Option<bool> {
        let current = regular(self.root, self.relative)?;
        Some(identity(&self.info) == identity(&current))
    }
}
