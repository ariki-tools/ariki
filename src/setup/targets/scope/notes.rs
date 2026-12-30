//! Preserve useful recommendations even when an unrelated scope cannot be resolved.
use super::super::Plan;
use super::{Packages, Path, Provider, Scope, config, linter_for};

#[derive(Default)]
pub(in crate::setup::targets) struct Selection {
    packages: Packages,
    incomplete: bool,
    notes: Vec<String>,
}

impl Scope {
    fn managed(&self, kind: &str) -> Option<&'static str> {
        let tool = linter_for(kind)?;
        let project = kind == "JavaScript" && self.provider == Provider::Project;
        (project || self.pins.contains(tool.bin)).then_some(tool.bin)
    }
}

impl Selection {
    pub(in crate::setup::targets) fn include(
        &mut self,
        cfg: &config::Config,
        root: &Path,
        dir: &Path,
        kind: &str,
    ) {
        let Ok(scope) = Scope::read(root, dir, kind) else {
            self.incomplete = true;
            self.notes.push(format!(
                "Check {kind} settings in {dir:?} and its parents for invalid or linked files."
            ));
            return;
        };
        scope.select(cfg, kind, &mut self.packages);
        if let Some(name) = scope.managed(kind) {
            self.notes.push(format!("Project settings in scope {dir:?} manage {name} or an alternative. Check the root lint configuration separately."));
        }
    }

    pub(in crate::setup::targets) fn finish(self) -> Plan {
        Plan {
            tools: self.packages.into_values().collect(),
            incomplete: self.incomplete,
            notes: self.notes,
        }
    }
}
