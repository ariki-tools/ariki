//! Match findings only within the same unique lexical declaration.
use super::Issues;
use std::{path::Path, time::Instant};

type Position = (usize, usize);
type Span = (Position, Position, String);

// Prism visits parents before children. The last enclosing span owns the token.
pub(super) fn owner(spans: &[Span], position: Position) -> &str {
    spans
        .iter()
        .rev()
        .find(|(start, end, _)| (*start..=*end).contains(&position))
        .map_or("[]", |(_, _, name)| name)
}

pub(super) fn assign(
    root: &Path,
    text: &[u8],
    issues: &mut Issues,
    deadline: Instant,
) -> Result<(), &'static str> {
    if issues.is_empty() {
        return Ok(());
    }
    let args = ["ruby", "-e", include_str!("scope.rb")];
    let out = super::runner::invoke(root, &args, text, deadline, 30)?;
    if !out.ok() {
        return Err("Cannot resolve Ruby scopes. Check syntax and Ruby with Prism.");
    }
    let spans: Vec<Span> = serde_json::from_str(&out.text).map_err(|_| "Invalid scope report.")?;
    for key in issues {
        key.owner = owner(&spans, (key.line, key.column)).to_owned();
    }
    Ok(())
}
