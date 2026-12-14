//! Trivy at push, when the project chose it (trivy.yaml, .trivyignore, or pinned in mise)
//! and the push touches a Dockerfile, infrastructure code or a lockfile: misconfigurations
//! and known vulnerabilities, high and critical, in the files the push changes.

use super::Findings;
use super::trivy_guard::compromised;
use crate::project::mise;
use crate::util::run;
use std::path::Path;

pub(super) const CONFIG: [&str; 3] = ["trivy.yaml", ".trivyignore", ".trivyignore.yaml"];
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
const TRIVY: &[&str] = &[
    "trivy",
    "fs",
    "--quiet",
    "--scanners",
    "vuln,misconfig",
    "--severity",
    "HIGH,CRITICAL",
    "--exit-code",
    "3",
    "--format",
    "template",
    "--template",
    "{{range .}}{{$t := .Target}}{{range .Misconfigurations}}{{$t}}:{{.CauseMetadata.StartLine}}: {{.Severity}} {{.ID}} {{.Title}}\n{{end}}{{range .Vulnerabilities}}{{$t}}: {{.Severity}} {{.VulnerabilityID}} {{.PkgName}} {{.InstalledVersion}} -> {{.FixedVersion}}\n{{end}}{{end}}",
    ".",
];

/// What trivy reads: container files, infrastructure code, lockfiles.
fn scanned(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let iac = ["tf", "tofu", "hcl", "yaml", "yml"].contains(&ext);
    let container = name.starts_with("Dockerfile") || name.starts_with("Containerfile");
    iac && !file.starts_with(".github/") || container || LOCKS.contains(&name)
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

/// One scan of the repository; findings (exit 3) kept to `touched`, any other failure a note.
fn scan(root: &Path, touched: &[&String]) -> Findings {
    let mut res = Findings::default();
    let argv = mise::command(root, "trivy", TRIVY);
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let out = run(&argv, root, 600);
    let first = out.text.lines().next().unwrap_or("");
    match out.code {
        0 => {}
        3 => {
            let report: Vec<String> = out.text.lines().map(|l| format!("[trivy] {l}")).collect();
            res.problems.extend(about(&report.join("\n"), touched));
        }
        _ => res.note(format!("trivy could not scan, skipped: {first}")),
    }
    res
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
    res.extend(scan(root, &touched));
    res
}

#[cfg(test)]
#[path = "trivy_test.rs"]
mod tests;
