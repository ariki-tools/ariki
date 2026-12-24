//! Read one literal program name. Never expand variables or shell expressions.
use std::path::Path;

pub(super) fn unquote(word: &str) -> &str {
    let quoted = |q: char| word.strip_prefix(q)?.strip_suffix(q);
    quoted('"').or_else(|| quoted('\'')).unwrap_or(word)
}

pub(super) fn first_word(command: &str) -> Option<&str> {
    let quote = command.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return command.split_whitespace().next();
    }
    let end = command[1..].find(quote)? + 2;
    let suffix = &command[end..];
    (suffix.is_empty() || suffix.starts_with(char::is_whitespace)).then_some(&command[..end])
}

pub(in crate::wiring::health) fn simple_path(command: &str) -> Option<&Path> {
    let path = unquote(command);
    if path.contains(['\'', '"', '$', ';', '|', '&', '>', '<', '`', '*', '?', '\\']) {
        return None;
    }
    if path == command && path.contains(char::is_whitespace) {
        return None;
    }
    Path::new(path).is_absolute().then_some(Path::new(path))
}
