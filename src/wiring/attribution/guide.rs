use super::*;
pub(super) fn edit(text: &str, policy: Attribution) -> String {
    if policy == Attribution::Client {
        return text
            .split_inclusive('\n')
            .filter(|line| line.trim_end_matches(['\r', '\n']) != RULE)
            .collect();
    }
    if text.lines().any(|line| line == RULE) {
        return text.into();
    }
    append(text)
}

fn append(text: &str) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let gap = if text.is_empty() || text.ends_with('\n') {
        ""
    } else {
        newline
    };
    format!("{text}{gap}{RULE}{newline}")
}

pub(super) fn save(path: &Path, content: &str) -> io::Result<()> {
    use std::io::Write;
    let parent = path.parent().ok_or_else(invalid)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(content.as_bytes())?;
    if let Some(meta) = metadata(path)? {
        tmp.as_file().set_permissions(meta.permissions())?;
        tmp.persist(path)?;
    } else {
        tmp.persist_noclobber(path)?;
    }
    Ok(())
}
