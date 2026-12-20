//! Print only the keys the reader should merge. Existing profiles are never read.
use super::Agent;
use crate::install::shell_quote;
use serde_json::json;

const CODEX: &str = r#"[tui]
status_line = ["model-with-reasoning", "current-dir", "git-branch", "context-remaining", "five-hour-limit", "weekly-limit"]"#;

pub fn snippet(agent: Agent) -> Result<String, String> {
    if agent == Agent::Codex {
        return Ok(CODEX.into());
    }
    let path = crate::updates::executable().map_err(|err| err.to_string())?;
    let exe = path.to_str().ok_or("Expected a UTF-8 executable path")?;
    let command = format!("{} statusline --agent {}", shell_quote(exe), agent.name());
    let mut line = json!({"type":"command","command":command});
    match agent {
        Agent::Cursor => {
            line["updateIntervalMs"] = json!(5000);
            line["timeoutMs"] = json!(2000);
        }
        Agent::Agy => line["stack_with_default"] = json!(true),
        _ => line["padding"] = json!(0),
    }
    serde_json::to_string_pretty(&json!({"statusLine":line})).map_err(|err| err.to_string())
}
