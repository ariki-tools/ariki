//! Compare a single reference table. Never load project settings or execute examples.
mod markdown;
mod reference;
mod report;
mod table;
use ariki::guard;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
struct Finding {
    kind: &'static str,
    line: Option<usize>,
    code: Option<&'static str>,
    expected: Option<&'static str>,
}

fn inspect(rows: &[table::Row<'_>], code: &'static str, expected: &'static str) -> Option<Finding> {
    let mut matches = rows.iter().filter(|row| row.code == code);
    let (kind, line) = match (matches.next(), matches.next()) {
        (_, Some(row)) => ("duplicate", Some(row.line)),
        (None, _) => ("missing", None),
        (Some(row), _) if row.decision != expected => ("wrong_decision", Some(row.line)),
        _ => return None,
    };
    Some(Finding {
        kind,
        line,
        code: Some(code),
        expected: Some(expected),
    })
}

fn compare(rows: &[table::Row<'_>]) -> Vec<Finding> {
    let known =
        guard::decisions().filter_map(|(code, decision)| inspect(rows, code, decision.as_str()));
    let unknown = rows
        .iter()
        .find(|row| guard::decisions().all(|(code, _)| code != row.code))
        .map(|row| Finding {
            kind: "unknown_rule",
            line: Some(row.line),
            code: None,
            expected: None,
        });
    known.chain(unknown).collect()
}

fn evaluate() -> Result<Vec<Finding>, &'static str> {
    let mut input = Vec::new();
    let rows = table::stdin(&mut input)?;
    if !rows.iter().all(markdown::guard_row) {
        return Err("invalid_row");
    }
    Ok(compare(&rows))
}

pub(crate) fn check(json: bool, against: Option<&Path>) -> u8 {
    if let Some(path) = against {
        return reference::check(path, json);
    }
    let result = evaluate();
    let (exit, status, reason, action) = match &result {
        Err(reason) => (2, "incomplete", *reason, "provide_table"),
        Ok(items) if items.is_empty() => (0, "pass", "decisions_match", "review_examples"),
        Ok(_) => (1, "mismatch", "rows_differ", "correct_table"),
    };
    report::render(json, status, reason, action, &result.unwrap_or_default());
    exit
}
