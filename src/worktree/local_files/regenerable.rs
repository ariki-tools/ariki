//! What a tool rebuilds, by name (`worktree.regenerable`).

/// One name of `worktree.regenerable`: with a `/` it is a path from the root, without it a whole
/// part of the path anywhere.
fn names(name: &str, path: &str) -> bool {
    let name = name.trim_matches('/');
    let below = |rest: &str| rest.is_empty() || rest.starts_with('/');
    match name.contains('/') {
        true => path.strip_prefix(name).is_some_and(below),
        false => !name.is_empty() && path.split('/').any(|part| part == name),
    }
}

pub(super) fn regenerable(path: &str, list: &[String]) -> bool {
    list.iter().any(|name| names(name, path))
}
