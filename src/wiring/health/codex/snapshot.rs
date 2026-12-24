use super::{Agent, Path, Scope, Value, hook_file, state};

pub(super) fn inventory<'a>(row: &'a Value, root: &Path) -> Option<&'a [Value]> {
    if !root.is_absolute()
        || row["cwd"].as_str()? != root.to_str()?
        || !row["warnings"].as_array()?.is_empty()
        || !row["errors"].as_array()?.is_empty()
    {
        return None;
    }
    Some(row["hooks"].as_array()?)
}

fn names(event: &str) -> Option<(&'static str, &'static str)> {
    Some(match event {
        "session-start" => ("sessionStart", "session_start"),
        "pre-tool" => ("preToolUse", "pre_tool_use"),
        "post-edit" => ("postToolUse", "post_tool_use"),
        "stop" => ("stop", "stop"),
        _ => return None,
    })
}

pub(super) struct Snapshot<'a> {
    hooks: &'a [Value],
    source: &'static str,
    path: &'a str,
}

impl<'a> Snapshot<'a> {
    pub(super) fn new(
        root: &Path,
        scope: Scope,
        path: &'a Path,
        result: &'a Value,
    ) -> Option<Self> {
        if !path.is_absolute()
            || (matches!(scope, Scope::Project) && path != root.join(hook_file(Agent::Codex)))
        {
            return None;
        }
        Some(Snapshot {
            hooks: inventory(result, root)?,
            source: scope.name(),
            path: path.to_str()?,
        })
    }

    pub(super) fn evidence(
        &self,
        event: &str,
        group: usize,
        index: usize,
        command: &Value,
    ) -> Option<String> {
        let (name, token) = names(event)?;
        let key = format!("{}:{token}:{group}:{index}", self.path);
        let mut matches = self.hooks.iter().filter(|h| h["key"] == key);
        let Some(hook) = matches.next() else {
            return self.absence(name);
        };
        if matches.next().is_some()
            || hook["source"] != self.source
            || hook["sourcePath"] != self.path
            || hook["eventName"] != name
            || hook["handlerType"] != "command"
        {
            return None;
        }
        state(hook, command)
    }

    fn absence(&self, name: &str) -> Option<String> {
        let unrelated = self.hooks.iter().all(|hook| {
            let source = hook["source"].as_str();
            let event = hook["eventName"].as_str();
            source.is_some_and(|s| s != self.source) || event.is_some_and(|e| e != name)
        });
        unrelated.then(|| "not listed, trust unknown".into())
    }
}
