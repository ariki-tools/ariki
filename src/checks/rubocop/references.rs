//! Only known source coordinates move with a finding. Other numbers in
//! messages, including indentation columns, must still match exactly.
use super::Key;

pub(super) fn normalized(key: &Key, message: &str) -> String {
    use regex::{Captures, Regex};
    use std::sync::LazyLock;
    static LINE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(\bon line |\bat |\.rb:)([0-9]+)\b").unwrap());
    if !matches!(
        key.rule.as_str(),
        "Layout/MultilineMethodCallIndentation"
            | "Layout/EndAlignment"
            | "Layout/BlockAlignment"
            | "Lint/DuplicateMethods"
    ) {
        return message.to_string();
    }
    LINE.replace_all(message, |caps: &Captures<'_>| {
        match caps[2].parse::<usize>() {
            Ok(n) => format!("{}@{:+}", &caps[1], n as i128 - key.line as i128),
            Err(_) => caps[0].to_string(),
        }
    })
    .into_owned()
}

pub(super) fn header(code: &[u8]) -> Option<&[u8]> {
    let line = code.trim_ascii_start();
    line.strip_prefix(b"def ")?;
    let open = line.iter().position(|b| *b == b'(')?;
    Some(&line[..=open])
}
