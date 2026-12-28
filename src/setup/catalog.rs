//! Tools selected by the repository style and detected languages.
use crate::project::Style;
use crate::util::{run_data, which};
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

/// The linter ariki runs for a language `km loc` reports.
pub(super) fn linter_for(language: &str) -> Option<Tool> {
    Some(match language {
        "Python" => tool("ruff", "Python lint and format", "ruff", ""),
        "JavaScript" | "TypeScript" | "JSX" | "TSX" | "JSON" | "CSS" => {
            tool("biome", "JS/TS/JSON/CSS lint", "biome", "")
        }
        "Shell" | "Bourne Shell" | "Bash" | "Zsh" => {
            tool("shellcheck", "shell lint", "shellcheck", "")
        }
        "Ruby" => tool("rubocop", "Ruby lint", "rubocop", ""),
        "Dockerfile" => tool("hadolint", "Dockerfile lint", "hadolint", ""),
        "YAML" => tool("actionlint", "GitHub workflow lint", "actionlint", ""),
        _ => return None,
    })
}

/// Languages of the repository, by lines of code.
fn languages(root: &Path) -> Vec<String> {
    let out = run_data(&["km", "loc", "--format", "json"], root, None, 60);
    let data: serde_json::Value = serde_json::from_str(&out.text).unwrap_or_default();
    let names = data["languages"].as_array().into_iter().flatten();
    names
        .filter_map(|l| l["name"].as_str().map(String::from))
        .collect()
}

/// Linters the project's own style config replaces.
fn replaced(tool: &Tool, style: &Style) -> bool {
    tool.bin == "biome" && style.own_js()
}

/// Everything ariki can use here, required first.
pub fn wanted(root: Option<&Path>) -> Vec<Tool> {
    let mut tools = vec![GIT, KIMUN];
    tools.extend(recommended(root));
    tools
}

pub(super) fn recommended(root: Option<&Path>) -> Vec<Tool> {
    let mut tools = vec![GITLEAKS, JUST, AST_GREP];
    let style = root.map(Style::detect).unwrap_or_default();
    if style.black_not_ruff() {
        tools.push(tool("black", "your Python formatter", "black", ""));
    }
    let langs = root
        .filter(|_| which("km"))
        .map(languages)
        .unwrap_or_default();
    let linters = langs.iter().filter_map(|l| linter_for(l));
    for tool in linters.filter(|t| !replaced(t, &style)) {
        if !tools.iter().any(|t| t.bin == tool.bin) {
            tools.push(tool);
        }
    }
    tools
}
