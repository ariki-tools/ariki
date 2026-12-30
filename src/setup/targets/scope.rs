//! Resolve a provider family once per directory, preserving project ownership.
use super::{BTreeMap, BTreeSet, Path, Tool, config, linter_for};
use crate::project::{BIOME, ESLINT, PRETTIER, RUFF};
use std::fs;
mod markers;
mod notes;
mod packages;
pub(super) use notes::Selection;

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Provider {
    #[default]
    Auto,
    Biome,
    Project,
    Black,
    Ruff,
}

#[derive(Default)]
pub(super) struct Scope {
    provider: Provider,
    pins: BTreeSet<String>,
    nested: Option<std::path::PathBuf>,
}

type Packages = BTreeMap<&'static str, Tool>;

pub(super) fn settings(root: &Path) -> Result<config::Config, ()> {
    config::parse(&markers::text(&root.join(".ariki.toml"))?).map_err(|_| ())
}

impl Scope {
    pub(super) fn read(root: &Path, dir: &Path, kind: &str) -> Result<Self, ()> {
        let mut scope = Self::default();
        if kind == "JSON" && !markers::biome_in_scope(root, dir)? {
            return Ok(scope);
        }
        for parent in dir.ancestors() {
            scope.inherit(&root.join(parent), kind)?;
            scope.record_source(parent, kind);
        }
        Ok(scope)
    }

    fn inherit(&mut self, base: &Path, kind: &str) -> Result<(), ()> {
        if self.provider == Provider::Auto {
            self.provider = markers::provider(base, kind)?;
        }
        markers::pins(base, &mut self.pins)
    }
}
