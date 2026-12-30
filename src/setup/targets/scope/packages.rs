//! Choose only packages needed by enabled actions.
use super::{Packages, Provider, Scope, config, linter_for};
impl Scope {
    fn add(&self, selected: &mut Packages, name: &str) {
        let Some(tool) = linter_for(name) else { return };
        if !self.pins.contains(tool.bin) {
            selected.insert(tool.bin, tool);
        }
    }

    pub(in crate::setup::targets) fn select(
        &self,
        cfg: &config::Config,
        kind: &str,
        selected: &mut Packages,
    ) {
        let lint = cfg.checks.linters;
        let format = cfg.hooks.post_edit && cfg.hooks.format;
        if lint && self.lint(kind) {
            self.add(selected, kind);
        }
        if let Some(tool) = self.format(kind, lint, format) {
            self.add(selected, tool);
        }
    }

    fn lint(&self, kind: &str) -> bool {
        match kind {
            "JSON" => self.provider == Provider::Biome,
            "JavaScript" => self.provider != Provider::Project,
            _ => true,
        }
    }

    fn format(&self, kind: &str, lint: bool, format: bool) -> Option<&'static str> {
        use Provider::*;
        match (kind, self.provider, format) {
            ("Python", Black, _) => (lint || format).then_some("Black"),
            ("Python", _, true) => Some("Python"),
            ("JSON" | "JavaScript", Biome, true) => Some("JavaScript"),
            _ => None,
        }
    }
}
