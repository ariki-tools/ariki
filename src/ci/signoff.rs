//! Tell GitHub that a commit passed the local CI: a commit status, like basecamp/gh-signoff.
//! Branch protection can then require it, and hosted CI keeps only what must run there.

use crate::util::{git, run, which};
use std::path::Path;

/// Set `context` to success on `sha`, which GitHub must already have.
pub fn signoff(root: &Path, context: &str, sha: &str, description: &str) -> Result<String, String> {
    if !which("gh") {
        return Err("signoff needs the GitHub CLI: brew install gh, then gh auth login".into());
    }
    if git(&["branch", "-r", "--contains", sha], root).is_empty() {
        return Err("push first: GitHub must have this commit before it can carry a status".into());
    }
    let endpoint = format!("repos/{{owner}}/{{repo}}/statuses/{sha}");
    let fields = [
        "-f".to_string(),
        "state=success".into(),
        "-f".into(),
        format!("context={context}"),
        "-f".into(),
        format!("description={description}"),
    ];
    let mut argv = vec!["gh", "api", "--silent", "-X", "POST", &endpoint];
    argv.extend(fields.iter().map(String::as_str));
    let out = run(&argv, root, 60);
    if out.ok() {
        Ok(format!(
            "signed off {} as {context} on GitHub",
            &sha[..sha.len().min(10)]
        ))
    } else {
        Err(format!("gh api failed: {}", out.text))
    }
}
