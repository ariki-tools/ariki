//! The precise indexers ariki knows: each writes a SCIP index of a project rooted where its
//! manifest is, from the compiler's own view of the code (types, methods, interfaces).

use crate::config::Config;
use crate::project::mise;
use crate::util::git;
use std::path::Path;

pub struct Indexer {
    pub tool: &'static str,
    /// A project root holds one of these.
    pub anchor: &'static [&'static str],
    /// `{out}` is the file to write, `{name}` the project's directory name.
    pub argv: &'static [&'static str],
    /// Where the tool writes when it takes no output path, relative to the project root.
    pub writes: Option<&'static str>,
}

pub const INDEXERS: [Indexer; 5] = [
    Indexer {
        tool: "scip-go",
        anchor: &["go.mod"],
        argv: &["scip-go", "--quiet", "--output", "{out}"],
        writes: None,
    },
    Indexer {
        tool: "scip-dart",
        anchor: &["pubspec.yaml"],
        argv: &["dart", "pub", "global", "run", "scip_dart", "./"],
        writes: Some("index.scip"),
    },
    Indexer {
        tool: "scip-typescript",
        anchor: &["tsconfig.json"],
        argv: &["scip-typescript", "index", "--output", "{out}"],
        writes: None,
    },
    Indexer {
        tool: "scip-python",
        anchor: &["pyproject.toml", "setup.py"],
        argv: &[
            "scip-python",
            "index",
            ".",
            "--project-name",
            "{name}",
            "--output",
            "{out}",
        ],
        writes: None,
    },
    Indexer {
        tool: "rust-analyzer",
        anchor: &["Cargo.toml"],
        argv: &["rust-analyzer", "scip", ".", "--output", "{out}"],
        writes: None,
    },
];

impl Indexer {
    /// The project chose it: named in `[index] tools`, or pinned in mise.
    pub fn chosen(&self, root: &Path, cfg: &Config) -> bool {
        cfg.index.tools.iter().any(|t| t == self.tool) || mise::pinned(root, self.tool)
    }

    /// The project roots it indexes: every directory holding its manifest, tracked or not,
    /// outside vendored code.
    pub fn roots(&self, root: &Path) -> Vec<String> {
        let listed = git(&["ls-files", "-co", "--exclude-standard"], root);
        let vendored = |f: &&str| {
            f.split('/')
                .any(|d| d == "vendor" || d == "node_modules" || d == "testdata")
        };
        let anchors = listed.lines().filter(|f| !vendored(f));
        let named = |f: &&str| self.anchor.iter().any(|a| f.rsplit('/').next() == Some(*a));
        let mut dirs: Vec<String> = anchors
            .filter(named)
            .map(|f| f.rsplit_once('/').map_or(".", |(d, _)| d).to_string())
            .collect();
        dirs.sort();
        dirs.dedup();
        dirs
    }

    /// The command for the project at `dir`, writing to `out`.
    pub fn command(&self, root: &Path, dir: &str, out: &Path) -> Vec<String> {
        let name = Path::new(dir).file_name().map_or_else(
            || root.file_name().unwrap_or_default().to_string_lossy(),
            |n| n.to_string_lossy(),
        );
        let fill = |a: &&str| {
            a.replace("{out}", &out.to_string_lossy())
                .replace("{name}", &name)
        };
        let argv: Vec<String> = self.argv.iter().map(fill).collect();
        let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
        mise::command(root, self.tool, &refs)
    }
}

/// The indexers this repository chose.
pub fn chosen(root: &Path, cfg: &Config) -> Vec<&'static Indexer> {
    INDEXERS.iter().filter(|i| i.chosen(root, cfg)).collect()
}

#[cfg(test)]
#[path = "indexers_test.rs"]
mod tests;
