//! osv-scanner's JSON report, read as one advisory per group of aliases on a package.

use serde_json::Value;
use std::path::Path;

/// One advisory on one package of one lockfile.
#[derive(Debug, PartialEq)]
pub struct Advisory {
    pub file: String,
    pub package: String,
    pub version: String,
    pub id: String,
    pub summary: String,
}

impl Advisory {
    pub fn key(&self) -> (&str, &str, &str) {
        (&self.file, &self.package, &self.id)
    }

    pub fn line(&self) -> String {
        let Advisory {
            file,
            package,
            version,
            id,
            summary,
        } = self;
        format!("[osv-scanner] {file}: {package} {version} {id} {summary}")
    }
}

/// The JSON report, whatever osv-scanner logged before or after it.
pub fn report(text: &str) -> Value {
    let start = match text.starts_with('{') {
        true => 0,
        false => text.find("\n{").map_or(text.len(), |i| i + 1),
    };
    let mut values = serde_json::Deserializer::from_str(&text[start..]).into_iter::<Value>();
    values.next().and_then(Result::ok).unwrap_or(Value::Null)
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn items(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// The summary osv-scanner gives the vulnerability `id` of a package.
fn summary(package: &Value, id: &Value) -> String {
    let found = items(&package["vulnerabilities"]).find(|v| v["id"] == *id);
    found.map(|v| text(&v["summary"])).unwrap_or_default()
}

/// Each group of aliases on a package, named by its first id.
fn on_package(file: &str, p: &Value) -> Vec<Advisory> {
    let advisory = |g: &Value| Advisory {
        file: file.to_string(),
        package: text(&p["package"]["name"]),
        version: text(&p["package"]["version"]),
        id: text(&g["ids"][0]),
        summary: summary(p, &g["ids"][0]),
    };
    items(&p["groups"]).map(advisory).collect()
}

/// The advisories in a report, each under the lockfile path it was given.
pub fn advisories(report: &Value, files: &[&str]) -> Vec<Advisory> {
    let mut out = vec![];
    for r in items(&report["results"]) {
        let path = Path::new(r["source"]["path"].as_str().unwrap_or_default());
        let named = files.iter().filter(|f| path.ends_with(f));
        if let Some(file) = named.max_by_key(|f| f.len()) {
            out.extend(items(&r["packages"]).flat_map(|p| on_package(file, p)));
        }
    }
    out
}

#[cfg(test)]
#[path = "osv_report_test.rs"]
mod tests;
