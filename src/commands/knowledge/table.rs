use super::markdown::{header, row, separator, unsupported};
use std::io::{self, IsTerminal, Read};

const LIMIT: u64 = 256 * 1024;
pub(super) use super::markdown::Row;

type Lines<'a> = std::iter::Enumerate<std::str::Lines<'a>>;

fn start(lines: &mut Lines<'_>) -> Result<(), &'static str> {
    let (_, first) = lines
        .find(|(_, s)| s.trim_start().starts_with('|') || unsupported(s))
        .ok_or("no_rows")?;
    if unsupported(first) {
        return Err("unsupported_markup");
    }
    let (_, second) = lines.next().ok_or("invalid_header")?;
    (header(first) && separator(second))
        .then_some(())
        .ok_or("invalid_header")
}

fn parse_row((index, text): (usize, &str)) -> Result<Row<'_>, &'static str> {
    if unsupported(text) {
        return Err("unsupported_markup");
    }
    row(index + 1, text.trim_end()).ok_or("invalid_row")
}

fn body(lines: Lines<'_>) -> Result<Vec<Row<'_>>, &'static str> {
    let rows = lines
        .take_while(|(_, line)| !line.trim().is_empty())
        .map(parse_row)
        .collect::<Result<Vec<_>, _>>()?;
    if rows.is_empty() {
        return Err("no_rows");
    }
    Ok(rows)
}

pub(super) fn read(input: impl Read, text: &mut Vec<u8>) -> Result<Vec<Row<'_>>, &'static str> {
    input
        .take(LIMIT + 1)
        .read_to_end(text)
        .map_err(|_| "unreadable_input")?;
    if text.len() > LIMIT as usize {
        return Err("input_too_large");
    }
    let text = std::str::from_utf8(text).map_err(|_| "unreadable_input")?;
    let mut lines = text.lines().enumerate();
    start(&mut lines)?;
    body(lines)
}

pub(super) fn stdin(text: &mut Vec<u8>) -> Result<Vec<Row<'_>>, &'static str> {
    let input = io::stdin();
    if input.is_terminal() {
        return Err("stdin_required");
    }
    read(input.lock(), text)
}
