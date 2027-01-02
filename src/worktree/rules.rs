//! What `clean` compares every worktree with, and what its commits do not tell: who uses it and
//! which files only it has.

use super::{base_branch, base_ref, in_use, local_files, main_root};
use crate::config::Config;
use std::path::{Path, PathBuf};

/// Read once for all of them.
pub(super) struct Rules {
    pub main: PathBuf,
    pub base: String,
    pub base_ref: String,
    regenerable: Vec<String>,
    processes: Option<Vec<in_use::Process>>,
}

impl Rules {
    pub fn new(root: &Path, cfg: &Config) -> Self {
        let base = base_branch(root, cfg);
        let wt = &cfg.worktree;
        Self {
            main: main_root(root),
            base_ref: base_ref(root, &base),
            base,
            regenerable: [&wt.regenerable[..], &wt.also_regenerable].concat(),
            processes: in_use::processes(),
        }
    }

    /// A process works in it, or it has files that exist nowhere else.
    pub fn at_risk(&self, tree: &Path) -> Option<String> {
        in_use::reason(tree, self.processes.as_deref())
            .or_else(|| local_files::reason(&self.main, tree, &self.regenerable))
    }

    /// Look at the processes again: removing the others takes time, and somebody may have moved
    /// in or written a file that git would not miss.
    pub fn at_risk_now(&mut self, tree: &Path) -> Option<String> {
        self.processes = in_use::processes();
        self.at_risk(tree)
    }
}
