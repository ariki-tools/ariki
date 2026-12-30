//! Preserve useful recommendations even when an unrelated scope cannot be resolved.
use super::super::Plan;
use super::{Packages, Path, Provider, Scope, config, linter_for};

#[derive(Default)]
pub(in crate::setup::targets) struct Selection {
    packages: Packages,
    incomplete: bool,
    notes: std::collections::BTreeSet<String>,
}

impl Scope {
    pub(super) fn record_source(&mut self, parent: &Path, kind: &str) {
        if parent.as_os_str().is_empty() || self.nested.is_some() {
            return;
        }
        self.nested = self.managed(kind).map(|_| parent.to_owned());
    }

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
            let dir = display_path(dir);
            self.incomplete = true;
            self.notes.insert(format!(
                "Check {kind} settings in {dir:?} and its parents for invalid or linked files."
            ));
            return;
        };
        scope.select(cfg, kind, &mut self.packages);
        if let (Some(dir), Some(name)) = (&scope.nested, scope.managed(kind)) {
            self.notes.insert(format!("Project settings in scope {dir:?} manage {name} or an alternative. Check the root lint configuration separately."));
        }
    }

    pub(in crate::setup::targets) fn finish(self) -> Plan {
        Plan {
            tools: self.packages.into_values().collect(),
            incomplete: self.incomplete,
            notes: self.notes.into_iter().collect(),
        }
    }
}

fn display_path(dir: &Path) -> &Path {
    match dir.as_os_str().is_empty() {
        true => Path::new("."),
        false => dir,
    }
}
