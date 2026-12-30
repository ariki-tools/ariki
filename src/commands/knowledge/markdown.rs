pub(super) struct Row<'a> {
    pub line: usize,
    pub code: &'a str,
    pub decision: &'a str,
}

fn cell<'a>(text: &'a str, marker: &str) -> &'a str {
    let s = text.trim();
    s.strip_prefix(marker)
        .and_then(|s| s.strip_suffix(marker))
        .unwrap_or(s)
}

fn description(text: &str) -> bool {
    static CELL: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"^(?:[^\\|]|\\.)+$").unwrap());
    CELL.is_match(text.trim_start())
}

pub(super) fn row(line: usize, text: &str) -> Option<Row<'_>> {
    let mut cells = text.strip_prefix('|')?.strip_suffix('|')?.splitn(3, '|');
    let code = cell(cells.next()?, "`");
    let decision = cell(cells.next()?, "**");
    if !description(cells.next()?) {
        return None;
    }
    Some(Row {
        line,
        code,
        decision,
    })
}

pub(super) fn header(text: &str) -> bool {
    let Some(cells) = text
        .trim_end()
        .strip_prefix('|')
        .and_then(|s| s.strip_suffix('|'))
    else {
        return false;
    };
    cells.split('|').count() == 3 && cells.split('|').all(|s| !s.trim().is_empty())
}

pub(super) fn separator(text: &str) -> bool {
    static LINE: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"^(\|\s*:?-{3,}:?\s*){3}\|\s*$").unwrap());
    LINE.is_match(text)
}

pub(super) fn unsupported(line: &str) -> bool {
    let trimmed = line.trim_start();
    line.contains("<!--") || trimmed.starts_with("```") || trimmed.starts_with("~~~")
}

pub(super) fn guard_row(row: &Row<'_>) -> bool {
    row.code.starts_with("guard.") && matches!(row.decision, "ask" | "deny" | "allow")
}
