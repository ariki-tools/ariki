// TOML errors can include the entire source line or a rejected private value.
pub(super) fn setting_error(err: toml::de::Error) -> String {
    let key = err
        .message()
        .strip_prefix("unknown field `")
        .and_then(|text| text.split_once('`'))
        .map(|(key, _)| key)
        .filter(|key| {
            key.len() <= 64 && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        });
    match key {
        Some(key) => format!(".ariki.toml: unknown field `{key}`"),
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
