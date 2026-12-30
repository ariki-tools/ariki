//! Tools selected by the repository style and detected languages.
use super::targets;
use std::path::Path;

/// A tool: the binary to look for, why, and how each installer provides it.
pub struct Tool {
    pub bin: &'static str,
    pub why: &'static str,
    pub brew: &'static str,
    pub cargo: &'static str,
}

const fn tool(
    bin: &'static str,
    why: &'static str,
    brew: &'static str,
    cargo: &'static str,
) -> Tool {
    Tool {
        bin,
        why,
        brew,
        cargo,
    }
}

pub const GIT: Tool = tool("git", "required: named hooks need 2.54+", "git", "");
pub const KIMUN: Tool = tool(
    "km",
    "required: code-health score",
    "lnds/kimun/kimun",
    "kimun",
);
const GITLEAKS: Tool = tool("gitleaks", "secrets in the stage", "gitleaks", "");
const JUST: Tool = tool(
    "just",
    "project tasks: just test, just lint",
    "just",
    "just",
);
const AST_GREP: Tool = tool(
    "ast-grep",
    "agent-mistake rules, code graph",
    "ast-grep",
    "ast-grep",
);

/// Only tools with a built-in installer mapping are eligible.
pub(super) fn linter_for(language: &str) -> Option<Tool> {
    Some(match language {
        "Black" => tool("black", "your Python formatter", "black", ""),
        "Python" => tool("ruff", "Python lint and format", "ruff", ""),
        "JavaScript" | "TypeScript" | "JSX" | "TSX" | "JSON" | "CSS" => {
            tool("biome", "JS/TS/JSON/CSS lint", "biome", "")
        }
        "Shell" | "Bourne Shell" | "Bash" | "Zsh" => {
            tool("shellcheck", "shell lint", "shellcheck", "")
        }
        "Ruby" => tool("rubocop", "Ruby lint", "rubocop", ""),
        "Dockerfile" => tool("hadolint", "Dockerfile lint", "hadolint", ""),
        "Workflow" => tool("actionlint", "GitHub workflow lint", "actionlint", ""),
        _ => return None,
    })
}

pub fn wanted(root: Option<&Path>) -> Vec<Tool> {
    let mut tools = vec![GIT, KIMUN];
    tools.extend(recommended(root).0);
    tools
}

pub(super) fn recommended(root: Option<&Path>) -> (Vec<Tool>, bool, Vec<String>) {
    let mut tools = vec![GITLEAKS, JUST, AST_GREP];
    let Some(root) = root else {
        return (tools, true, vec![]);
    };
    let Ok(plan) = targets::plan(root) else {
        return (tools, false, vec![]);
    };
    tools.extend(plan.tools);
    (tools, !plan.incomplete, plan.notes)
}
