//! One line of ast-grep's JSON stream, read as a function or a call.

use super::scan::{Call, Def};
use serde_json::Value;

pub enum Found {
    Def(Def),
    Call(Call),
}

fn line_of(position: &Value) -> usize {
    position["line"].as_u64().unwrap_or(0) as usize + 1
}

fn text<'a>(hit: &'a Value, path: &[&str]) -> &'a str {
    let value = path.iter().fold(hit, |v, key| &v[*key]);
    value.as_str().unwrap_or_default()
}

fn offset(node: &Value) -> Option<usize> {
    let start = node["range"]["byteOffset"]["start"].as_u64();
    start.map(|n| n as usize)
}

/// The text before the body; without a body, the first line.
fn head(hit: &Value) -> &str {
    let whole = text(hit, &["text"]);
    let body = offset(&hit["metaVariables"]["single"]["B"]).zip(offset(hit));
    let before = body.and_then(|(b, from)| whole.get(..b.checked_sub(from)?));
    before.unwrap_or_else(|| whole.lines().next().unwrap_or_default())
}

/// Without `pub`, `pub(…)` or `export`: visibility never changes how a call is written.
fn plain(head: &str) -> &str {
    let head = head.trim_start();
    let rest = ["export default ", "export ", "pub "]
        .iter()
        .find_map(|p| head.strip_prefix(p));
    let scoped = head
        .strip_prefix("pub(")
        .and_then(|r| Some(&r[r.find(')')? + 1..]));
    rest.or(scoped).map_or(head, plain)
}

/// The head without visibility and with its spaces collapsed: layout alone never changes a
/// signature.
pub fn signature(hit: &Value) -> String {
    let words = plain(head(hit)).split_whitespace();
    words.collect::<Vec<_>>().join(" ")
}

fn def(hit: &Value, name: String, file: String) -> Def {
    Def {
        start: line_of(&hit["range"]["start"]),
        end: line_of(&hit["range"]["end"]),
        signature: signature(hit),
        name,
        file,
    }
}

pub fn read(line: &str) -> Option<Found> {
    let hit: Value = serde_json::from_str(line).ok()?;
    parse(&hit)
}

pub(super) fn parse(hit: &Value) -> Option<Found> {
    let name = text(hit, &["metaVariables", "single", "N", "text"]).to_string();
    let file = text(hit, &["file"]).to_string();
    match text(hit, &["ruleId"]) {
        "def" => Some(Found::Def(def(hit, name, file))),
        "call" => Some(Found::Call(Call {
            line: line_of(&hit["range"]["start"]),
            name,
            file,
        })),
        _ => None,
    }
}

#[cfg(test)]
#[path = "hit_test.rs"]
mod tests;
