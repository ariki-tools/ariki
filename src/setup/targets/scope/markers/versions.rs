use super::{Path, text};
use std::collections::BTreeSet;
pub(in crate::setup::targets::scope) fn pins(
    base: &Path,
    names: &mut BTreeSet<String>,
) -> Result<(), ()> {
    if ["mise", ".config", ".config/mise", ".mise"]
        .iter()
        .any(|p| base.join(p).is_symlink())
    {
        return Err(());
    }
    for file in [
        "mise.toml",
        ".mise.toml",
        "mise/config.toml",
        ".config/mise.toml",
        ".config/mise/config.toml",
        ".mise/config.toml",
        "mise.local.toml",
        ".mise.local.toml",
    ] {
        let data = text(&base.join(file))?
            .parse::<toml::Table>()
            .map_err(|_| ())?;
        if let Some(tools) = data.get("tools") {
            names.extend(tools.as_table().ok_or(())?.keys().map(|key| short(key)));
        }
    }
    let versions = text(&base.join(".tool-versions"))?;
    names.extend(
        versions
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .map(short),
    );
    Ok(())
}

fn short(key: &str) -> String {
    let key = key.split('[').next().unwrap_or(key);
    key.rsplit(['/', ':']).next().unwrap_or(key).to_owned()
}
