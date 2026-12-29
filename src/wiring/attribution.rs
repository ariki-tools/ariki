//! Configure future messages at init time. Never edit Git history or commit text.
use super::{Agent, Path, Value, fs, invalid, io, object};
use crate::config::{self, Attribution};
use io::Result;

const RULE: &str = "- Omit automatic AI co-author trailers and generated-by footers from commits and PR/MR descriptions. Preserve human credits, required disclosures and sign-offs.";

pub(crate) fn policy(root: &Path) -> Result<Attribution> {
    let config = config::load(Some(root)).map_err(io::Error::other)?;
    Ok(config.commit.agent_attribution)
}

mod guide;
mod native;
pub(super) use native::claude;

fn manages_guide(agents: &[Agent], policy: Attribution) -> bool {
    policy != Attribution::Preserve && agents.iter().any(|a| *a != Agent::Claude)
}

fn metadata(path: &Path) -> Result<Option<fs::Metadata>> {
    match path.symlink_metadata() {
        Ok(meta) => regular(meta).map(Some),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
fn regular(meta: fs::Metadata) -> Result<fs::Metadata> {
    if meta.is_file() {
        return Ok(meta);
    }
    Err(io::Error::other("expected a regular AGENTS.md file"))
}
fn read(root: &Path) -> Result<Option<String>> {
    let path = root.join("AGENTS.md");
    if metadata(&path)?.is_none() {
        return Ok(None);
    }
    fs::read_to_string(path).map(Some)
}

fn linked(root: &Path) -> bool {
    root.join("AGENTS.md").is_symlink()
}

pub(crate) fn preflight(root: &Path, agents: &[Agent]) -> Result<Attribution> {
    let mode = policy(root)?;
    if manages_guide(agents, mode) && !linked(root) {
        read(root)?;
    }
    Ok(mode)
}

pub(crate) fn instructions(
    root: &Path,
    agents: &[Agent],
    mode: Attribution,
) -> Result<Option<String>> {
    if agents.is_empty() {
        return Ok(None);
    }
    if !manages_guide(agents, mode) {
        return Ok(Some(message(mode)));
    }
    if linked(root) {
        return Ok(Some(
            "Skipped attribution guidance for linked AGENTS.md. Review its target separately."
                .into(),
        ));
    }
    update_guide(root, mode).map(Some)
}

fn message(mode: Attribution) -> String {
    format!(
        "Requested agent attribution: {mode:?}. Existing Claude project credits and includeCoAuthoredBy take priority over omission. Project settings override personal defaults. AGENTS.md cannot override client-injected trailers."
    )
}

fn update_guide(root: &Path, mode: Attribution) -> Result<String> {
    let Some(original) = read(root)? else {
        return Ok(
            "Attribution guidance skipped. Create AGENTS.md with your project instructions first."
                .into(),
        );
    };
    let Some(next) = guide::edit(&original, mode) else {
        return Ok(
            "Review the edited or moved attribution section in AGENTS.md. Left unchanged.".into(),
        );
    };
    if next != original {
        guide::save(&root.join("AGENTS.md"), &next)?;
    }
    Ok(message(mode))
}

#[cfg(test)]
#[path = "attribution_test.rs"]
mod tests;
