//! Match findings only within the same unique lexical declaration.
use super::Issues;
use std::{path::Path, time::Instant};

type Span = (usize, usize, String);

pub(super) fn owner(spans: &[Span], line: usize) -> Option<&str> {
    let mut enclosing = spans
        .iter()
        .rev()
        .filter(|(a, b, _)| (*a..=*b).contains(&line));
    let Some((start, _, name)) = enclosing.next() else {
        return Some("[]");
    };
    if enclosing.any(|(parent, _, _)| parent >= start) {
        return None;
    }
    (spans.iter().filter(|(_, _, s)| s == name).count() == 1).then_some(name)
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
        key.owner = owner(&spans, key.line)
            .ok_or("Ambiguous Ruby scope.")?
            .to_owned();
    }
    Ok(())
}
