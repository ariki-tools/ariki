//! Trivy at push, when the project chose it (trivy.yaml, .trivyignore, or pinned in mise)
//! and the push touches a Dockerfile, infrastructure code or a lockfile: misconfigurations
//! and known vulnerabilities, high and critical, in the files the push changes.

use super::Findings;
use super::tool::{Linter, run_tool};
use crate::project::mise;
use crate::util::run;
use std::path::Path;

const CONFIG: [&str; 3] = ["trivy.yaml", ".trivyignore", ".trivyignore.yaml"];
/// Releases published by the March 2026 compromise (GHSA-69fq-xp46-6x23).
const COMPROMISED: [&str; 3] = ["0.69.4", "0.69.5", "0.69.6"];
const LOCKS: [&str; 12] = [
    "Cargo.lock",
    "go.mod",
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "bun.lock",
    "uv.lock",
    "poetry.lock",
    "Gemfile.lock",
    "composer.lock",
    "pubspec.lock",
    "requirements.txt",
];
const TRIVY: Linter = (
    "trivy",
    &[
        "trivy",
        "fs",
        "--quiet",
        "--scanners",
        "vuln,misconfig",
        "--severity",
        "HIGH,CRITICAL",
        "--exit-code",
        "1",
        "--format",
        "template",
        "--template",
        "{{range .}}{{$t := .Target}}{{range .Misconfigurations}}{{$t}}:{{.CauseMetadata.StartLine}}: {{.Severity}} {{.ID}} {{.Title}}\n{{end}}{{range .Vulnerabilities}}{{$t}}: {{.Severity}} {{.VulnerabilityID}} {{.PkgName}} {{.InstalledVersion}} -> {{.FixedVersion}}\n{{end}}{{end}}",
        ".",
    ],
);

/// What trivy reads: container files, infrastructure code, lockfiles.
fn scanned(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let iac = ["tf", "tofu", "hcl", "yaml", "yml"].contains(&ext);
    let container = name.starts_with("Dockerfile") || name.starts_with("Containerfile");
    iac && !file.starts_with(".github/") || container || LOCKS.contains(&name)
}

/// The installed version, when it is one of the compromised releases.
fn compromised(root: &Path) -> Option<String> {
    let argv = mise::command(root, "trivy", &["trivy", "--version"]);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    bad_version(&run(&argv, root, 60).text)
}

/// `trivy --version` names a compromised release.
fn bad_version(text: &str) -> Option<String> {
    let version = text.lines().find_map(|l| l.strip_prefix("Version: "))?;
    COMPROMISED.contains(&version).then(|| version.to_string())
}

/// Report lines about the files the push changes; None when none are left.
fn about(report: &str, files: &[&String]) -> Option<String> {
    let changed = |l: &&str| {
        let target = l.split_once("] ").map_or(*l, |(_, t)| t);
        let path = target.split(':').next().unwrap_or("");
        files.iter().any(|f| f.as_str() == path)
    };
    let kept: Vec<&str> = report.lines().filter(changed).collect();
    (!kept.is_empty()).then(|| kept.join("\n"))
}

/// High and critical findings in the files the push changes.
pub fn trivy(root: &Path, files: &[String]) -> Findings {
    let mut res = Findings::default();
    let chosen = CONFIG.iter().any(|c| root.join(c).exists()) || mise::pinned(root, "trivy");
    let touched: Vec<&String> = files.iter().filter(|f| scanned(f)).collect();
    if !chosen || touched.is_empty() {
        return res;
    }
    if let Some(version) = compromised(root) {
        res.fail(format!(
            "trivy {version} is a compromised release (GHSA-69fq-xp46-6x23): not run; pin a safe version"
        ));
        return res;
    }
    let found = run_tool(root, root, TRIVY, &[]);
    let problems = found.problems.iter().filter_map(|p| about(p, &touched));
    res.problems.extend(problems);
    res.notes.extend(found.notes);
    res
}

#[cfg(test)]
#[path = "trivy_test.rs"]
mod tests;
