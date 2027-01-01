//! Explain where a diff intersects a reported block, without exposing source text.
use super::Location;

/// Inclusive, one-based lines in the candidate.
pub(super) type Span = (usize, usize);

pub(super) fn first_overlap(loc: &Location, ranges: &[Span]) -> Option<Span> {
    ranges.iter().find_map(|&(start, end)| {
        let first = start.max(loc.start_line);
        let last = end.min(loc.end_line);
        (first <= last).then_some((first, last))
    })
}

fn overlap_message(file: &str, loc: &Location, (first, last): Span) -> String {
    let span = if first == last {
        format!("line {first}")
    } else {
        format!("lines {first}-{last}")
    };
    format!(
        "Added lines overlap a duplicate block at {file:?}:{}-{}. Review {span} first. \
         Compare matches with `km dups --show-all --format json`.",
        loc.start_line, loc.end_line
    )
}

pub(super) fn check_file(
    file: &str,
    locations: &[Location],
    ranges: &[Span],
) -> Result<(), String> {
    for loc in locations {
        if let Some(span) = first_overlap(loc, ranges) {
            return Err(overlap_message(file, loc, span));
        }
    }
    Ok(())
}
