//! Detect possible wrapped invocations for review. Never execute or expand them.

/// The caller has already ruled out a direct registration for this event.
pub(super) fn ambiguous(command: &str, target: &str) -> bool {
    let Some(args) = target.strip_prefix("ariki ") else {
        return false;
    };
    let expected: Vec<_> = args.split_whitespace().collect();
    substitution(command, &expected)
        || command.split('`').any(|piece| invokes(piece, &expected))
        || command
            .split([';', '|', '&', '\n', '(', '<', '>'])
            .any(|part| invokes(part, &expected))
}

fn substitution(command: &str, expected: &[&str]) -> bool {
    let Some((prefix, body)) = command.split_once("$(") else {
        return false;
    };
    if prefix.split_whitespace().any(prints_text) {
        return false;
    }
    body.split(')').skip(1).any(|tail| {
        tail.trim_start_matches('"')
            .split_whitespace()
            .take(expected.len())
            .eq(expected.iter().copied())
    })
}

fn invokes(part: &str, expected: &[&str]) -> bool {
    let words: Vec<_> = part
        .split_whitespace()
        .map(|word| word.trim_matches(['\'', '"', '`', ')']))
        .take_while(|word| !prints_text(word))
        .collect();
    words
        .windows(expected.len() + 1)
        .any(|window| &window[1..] == expected && possible_launcher(window[0]))
}

fn prints_text(word: &str) -> bool {
    matches!(word.rsplit('/').next(), Some("echo" | "printf"))
}

fn possible_launcher(word: &str) -> bool {
    let name = word.rsplit('/').next().unwrap_or_default();
    name.trim_end_matches('}') == "ariki" || name.contains('$')
}

#[cfg(test)]
#[path = "launcher_test.rs"]
mod tests;
