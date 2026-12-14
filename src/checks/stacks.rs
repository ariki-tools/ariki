//! The stack tools ariki knows: when a project chose one, where it runs and how it is called
//! for compact, one-line-per-finding output. shfmt is a formatter: see `formatters`.

use super::lint::file_kind;
use crate::project::{mise, nearest};
use std::path::{Path, PathBuf};

pub struct Profile {
    pub tool: &'static str,
    /// Any of these, from the file's directory up to the root, means the project chose it.
    pub config: &'static [&'static str],
    /// The tool runs from the nearest directory holding one of these (the root without).
    pub anchor: &'static [&'static str],
    pub applies: fn(&str) -> bool,
    pub argv: &'static [&'static str],
    /// Takes package directories (`./internal/x`) instead of files.
    pub by_package: bool,
    /// Has no "new issues only" mode: its report is kept to the lines the change adds.
    pub added_only: bool,
    /// Written before each file, as one argument (`--path=`).
    pub flag: &'static str,
}

const GOLANGCI: [&str; 4] = [
    ".golangci.yml",
    ".golangci.yaml",
    ".golangci.toml",
    ".golangci.json",
];
const TYPOS: [&str; 3] = [".typos.toml", "_typos.toml", "typos.toml"];
const BUF: [&str; 2] = ["buf.yaml", "buf.work.yaml"];

pub const PROFILES: [Profile; 5] = [
    Profile {
        tool: "golangci-lint",
        config: &GOLANGCI,
        anchor: &["go.mod"],
        applies: |f| f.ends_with(".go"),
        argv: &[
            "golangci-lint",
            "run",
            "--show-stats=false",
            "--new-from-rev=HEAD",
            "--output.text.print-issued-lines=false",
        ],
        by_package: true,
        added_only: false,
        flag: "",
    },
    Profile {
        tool: "squawk",
        config: &[".squawk.toml"],
        anchor: &[".squawk.toml"],
        applies: |f| f.ends_with(".sql") && f.split('/').any(|d| d.starts_with("migration")),
        argv: &["squawk", "--reporter", "gcc"],
        by_package: false,
        added_only: false,
        flag: "",
    },
    Profile {
        tool: "zizmor",
        config: &["zizmor.yml", ".github/zizmor.yml"],
        anchor: &[],
        applies: |f| file_kind(f) == "workflow",
        argv: &[
            "zizmor",
            "--quiet",
            "--offline",
            "--min-severity",
            "medium",
            "--format",
            "github",
        ],
        by_package: false,
        added_only: false,
        flag: "",
    },
    Profile {
        tool: "typos",
        config: &TYPOS,
        anchor: &TYPOS,
        applies: |_| true,
        argv: &["typos", "--force-exclude", "--format", "brief"],
        by_package: false,
        added_only: true,
        flag: "",
    },
    Profile {
        tool: "buf",
        config: &BUF,
        anchor: &BUF,
        applies: |f| f.ends_with(".proto"),
        argv: &["buf", "lint", "--error-format", "text"],
        by_package: false,
        added_only: true,
        flag: "--path=",
    },
];

impl Profile {
    /// The project chose the tool for this file: its config is on the way up, or mise pins it.
    pub fn chosen(&self, root: &Path, file: &str) -> bool {
        (self.applies)(file)
            && (nearest(root, file, self.config).is_some() || mise::pinned(root, self.tool))
    }

    /// Where the tool runs for this file: the nearest anchor, or the root.
    pub fn cwd(&self, root: &Path, file: &str) -> PathBuf {
        nearest(root, file, self.anchor).unwrap_or_else(|| root.to_path_buf())
    }

    /// What the tool is given for a file, relative to where it runs.
    pub fn argument(&self, root: &Path, cwd: &Path, file: &str) -> String {
        let path = root.join(file);
        if !self.by_package {
            let rel = path.strip_prefix(cwd).unwrap_or(&path).display();
            return format!("{}{rel}", self.flag);
        }
        let dir = path.parent().unwrap_or(root);
        let rel = dir.strip_prefix(cwd).unwrap_or(dir).display().to_string();
        if rel.is_empty() {
            ".".into()
        } else {
            format!("./{rel}")
        }
    }
}
