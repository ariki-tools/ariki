//! Filling the `.ariki.toml` template: values go in, the comments stay where they were.

/// `key = ""   # comment` → `key = "value"   # comment`, the comment kept in its column.
pub(super) fn set_value(text: &str, key: &str, value: &str) -> String {
    let empty = format!("{key} = \"\"");
    let line = text.lines().find(|l| l.starts_with(&empty));
    let Some(line) = line else {
        return text.to_string();
    };
    let comment = line.find('#').map_or("", |i| &line[i..]);
    let set = format!("{key} = \"{value}\"");
    let column = line.find('#').unwrap_or(0).max(set.len() + 1);
    text.replacen(line, format!("{set:column$}{comment}").trim_end(), 1)
}

#[cfg(test)]
#[path = "template_test.rs"]
mod tests;
