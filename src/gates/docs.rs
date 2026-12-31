//! Documentation drift at the change, index and committed-range boundaries.
use crate::checks::Findings;
use crate::util::{Output, run_data};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Deserialize)]
struct Impact {
    documentation: Documentation,
}
#[derive(Deserialize)]
struct Documentation {
    stale: Vec<Document>,
}
#[derive(Deserialize)]
struct Document {
    document: String,
    signal: String,
    describes: Vec<String>,
}

fn report(output: Output, scope: Option<&[String]>) -> Result<Findings, &'static str> {
    if !output.ok() {
        return Err("km impact failed. Check km --version and the comparison base.");
    }
    let impact: Impact = serde_json::from_str(&output.text).map_err(
        |_| "Expected a documentation report from km impact. Check your version of kimün.",
    )?;
    let mut result = Findings::default();
    for doc in impact.documentation.stale {
        if let Some(file) = doc.affected(scope) {
            result.fail(format!(
                "Review and update {:?} with the change to {file:?}.",
                doc.document
            ));
        }
    }
    Ok(result)
}

impl Document {
    fn affected(&self, scope: Option<&[String]>) -> Option<&String> {
        if !matches!(self.signal.as_str(), "declared" | "referenced") {
            return None;
        }
        self.describes
            .iter()
            .find(|file| scope.is_none_or(|paths| paths.contains(file)))
    }
}

fn record(res: &mut Findings, result: Result<Findings, &str>) {
    match result {
        Ok(findings) => res.extend(findings),
        Err(message) => res.fail(format!("Documentation check: {message}")),
    }
}

fn impact(root: &Path, range: &[&str], patch: Option<&str>) -> Output {
    let mut args = vec!["km", "impact", "--format", "json"];
    args.extend_from_slice(range);
    run_data(&args, root, patch, 30)
}

pub(super) fn session(res: &mut Findings, root: &Path, files: &[String]) {
    let output = impact(root, &["--since-ref", "HEAD"], None);
    record(res, report(output, Some(files)));
}

pub(super) fn committed(res: &mut Findings, root: &Path, base: &str) {
    let output = impact(root, &["--since-ref", base, "--until-ref", "HEAD"], None);
    record(res, report(output, None));
}

pub(super) fn staged(
    res: &mut Findings,
    root: &Path,
    enabled: bool,
    own: Option<&BTreeSet<String>>,
) {
    record(res, staged_report(root, enabled, own));
}

fn staged_report(
    root: &Path,
    enabled: bool,
    own: Option<&BTreeSet<String>>,
) -> Result<Findings, &'static str> {
    if !super::index_docs::required(root, enabled)? {
        return Ok(Findings::default());
    }
    let patch = super::index_docs::patch(root, own)?;
    if patch.is_empty() {
        return Ok(Findings::default());
    }
    report(impact(root, &["--diff", "-"], Some(&patch)), None)
}
