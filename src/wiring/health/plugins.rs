//! Inspect enabled Claude user plugins with inline hooks only.
use super::{
    Agent, Path, Value, commands,
    external::{groups, has_ariki},
    read,
};
fn manifest(cache: &Path, install: &Value) -> Option<Value> {
    if install["scope"] != "user" {
        return None;
    }
    let dir = install["installPath"].as_str()?;
    let file = Path::new(dir)
        .join(".claude-plugin/plugin.json")
        .canonicalize()
        .ok()?;
    if !file.starts_with(cache) || !file.is_file() {
        return None;
    }
    read(&file).ok().flatten()
}

fn plugin_bad(data: Value) -> bool {
    groups(&data)
        .flat_map(commands)
        .any(|c| c.starts_with("bash '${CLAUDE_PLUGIN_ROOT}/"))
}

fn plugins(home: &Path, settings: &Value) -> bool {
    let base = home.join(".claude/plugins");
    let Ok(cache) = base.join("cache").canonicalize() else {
        return false;
    };
    if !home
        .canonicalize()
        .is_ok_and(|base| cache.starts_with(base))
    {
        return false;
    }
    let Ok(Some(registry)) = read(&base.join("installed_plugins.json")) else {
        return false;
    };
    let enabled = |name: &str| settings["enabledPlugins"][name] == true;
    registry["plugins"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| enabled(name))
        .flat_map(|(_, list)| list.as_array().into_iter().flatten())
        .filter_map(|install| manifest(&cache, install))
        .any(plugin_bad)
}

pub(super) fn warning(home: &Path, agent: Agent, data: &Value) -> bool {
    let mut bad = false;
    if agent == Agent::Claude && plugins(home, data) {
        println!(
            "  user plugin: single quotes prevent CLAUDE_PLUGIN_ROOT expansion. Check the plugin version."
        );
        bad = true;
    }
    if has_ariki(data) {
        println!("  user Ariki hooks present. Check for overlap with project hooks.")
    }
    bad
}
