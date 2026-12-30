use super::Row;
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Finding {
    pub kind: &'static str,
    pub reference_line: Option<usize>,
    pub line: Option<usize>,
}

impl Finding {
    pub(super) fn missing(row: &Row<'_>) -> Self {
        Self {
            kind: "missing",
            reference_line: Some(row.line),
            line: None,
        }
    }

    pub(super) fn inspect(
        row: &Row<'_>,
        expected: Option<&Row<'_>>,
        duplicate: bool,
    ) -> Option<Self> {
        let kind = difference(row, expected, duplicate)?;
        Some(Self {
            kind,
            reference_line: expected.map(|r| r.line),
            line: Some(row.line),
        })
    }
}

fn difference(row: &Row<'_>, expected: Option<&Row<'_>>, duplicate: bool) -> Option<&'static str> {
    match (duplicate, expected) {
        (true, _) => Some("duplicate"),
        (_, None) => Some("unexpected"),
        (_, Some(r)) if r.decision != row.decision => Some("wrong_value"),
        _ => None,
    }
}
