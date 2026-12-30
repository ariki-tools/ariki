use super::{BIOME, ESLINT, PRETTIER, Path, Provider, RUFF, fs};

mod versions;
pub(super) use versions::pins;

mod input;
use input::any;
pub(super) use input::text;
pub(super) fn provider(base: &Path, kind: &str) -> Result<Provider, ()> {
    match kind {
        "JavaScript" | "JSON" => javascript(base),
        "Python" => python(base),
        _ => Ok(Provider::Auto),
    }
}

fn package_style(base: &Path) -> Result<bool, ()> {
    let raw = text(&base.join("package.json"))?;
    if raw.is_empty() {
        return Ok(false);
    }
    let pkg: serde_json::Value = serde_json::from_str(&raw).map_err(|_| ())?;
    Ok(!pkg["eslintConfig"].is_null() || !pkg["prettier"].is_null())
}

fn javascript(base: &Path) -> Result<Provider, ()> {
    if any(base, BIOME)? {
        return Ok(Provider::Biome);
    }
    if any(base, ESLINT)? || any(base, PRETTIER)? || package_style(base)? {
        return Ok(Provider::Project);
    }
    Ok(Provider::Auto)
}

fn python(base: &Path) -> Result<Provider, ()> {
    let project = text(&base.join("pyproject.toml"))?
        .parse::<toml::Table>()
        .map_err(|_| ())?;
    let has = |key: &str| project.get("tool").and_then(|t| t.get(key)).is_some();
    if any(base, RUFF)? || has("ruff") {
        return Ok(Provider::Ruff);
    }
    if has("black") {
        return Ok(Provider::Black);
    }
    Ok(Provider::Auto)
}

pub(super) fn biome_in_scope(root: &Path, dir: &Path) -> Result<bool, ()> {
    for parent in dir.ancestors() {
        if any(&root.join(parent), BIOME)? {
            return Ok(true);
        }
    }
    Ok(false)
}
