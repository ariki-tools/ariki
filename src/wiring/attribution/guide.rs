use super::*;

const MARKER: &str = "<!-- ariki:attribution -->";

fn block(text: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    format!("{nl}{nl}## Commit attribution{nl}{nl}{RULE} {MARKER}{nl}")
}

/// Only remove an intact final block. People may edit or move instructions.
pub(super) fn edit(text: &str, mode: Attribution) -> Option<String> {
    let section = block(text);
    match (mode, text.strip_suffix(&section)) {
        (Attribution::Client, Some(before)) => Some(before.into()),
        (_, Some(_)) => Some(text.into()),
        _ if text.contains(MARKER) => None,
        (Attribution::Omit, None) => Some(format!("{text}{section}")),
        _ => Some(text.into()),
    }
}

pub(super) fn save(path: &Path, content: &str) -> io::Result<()> {
    use std::io::Write;
    let parent = path.parent().ok_or_else(invalid)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(content.as_bytes())?;
    let meta = metadata(path)?.ok_or_else(invalid)?;
    tmp.as_file().set_permissions(meta.permissions())?;
    tmp.persist(path)?;
    Ok(())
}
