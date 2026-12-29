fn identifier(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 64
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

// TOML errors can include the entire source line or a rejected private value.
pub(super) fn setting_error(err: toml::de::Error) -> String {
    let key = err
        .message()
        .strip_prefix("unknown field `")
        .and_then(|text| text.split_once('`'))
        .map(|(key, _)| key)
        .filter(|key| identifier(key));
    if let Some(key) = key {
        return format!(".ariki.toml: unknown field `{key}`");
    }
    // Only accept the separate path suffix. The message itself can contain arbitrary values.
    let text = err.to_string();
    let path = text
        .strip_prefix(err.message())
        .and_then(|s| s.strip_prefix("\nin `"))
        .and_then(|s| s.strip_suffix("`\n"))
        .filter(|s| s.len() <= 128 && s.split('.').all(identifier));
    match path {
        Some(path) => format!(".ariki.toml: check the type and value of {path}"),
        None => ".ariki.toml: check setting names, types and values".into(),
    }
}

pub(super) fn settings(user: &str) -> Result<toml::Table, String> {
    user.parse::<toml::Table>().map_err(|err| {
        let offset = err.span().map_or(0, |span| span.start);
        let line = user.bytes().take(offset).filter(|b| *b == b'\n').count() + 1;
        format!(".ariki.toml: check TOML syntax near line {line}")
    })
}
