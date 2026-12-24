//! Installation and diagnostics must agree on the event, handler shape and command.
use super::Value;
mod handler;
use handler::expected_handler;

#[derive(PartialEq)]
pub(super) enum Presence {
    Missing,
    Default,
    Custom,
    Duplicate,
    Invalid,
    Ambiguous,
}

fn groups<'a>(data: &'a Value, pointer: &str) -> Vec<&'a Value> {
    if pointer.starts_with("/hooks/") {
        return data
            .pointer(pointer)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .collect();
    }
    // Antigravity can put the same event under any named block.
    let event = pointer.rsplit('/').next().unwrap();
    data.as_object()
        .into_iter()
        .flat_map(|map| map.values())
        .filter_map(|block| block[event].as_array())
        .flatten()
        .collect()
}

fn candidates(group: &Value) -> impl Iterator<Item = (bool, &Value)> {
    std::iter::once((false, group)).chain(
        group["hooks"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|h| (true, h)),
    )
}

pub(super) fn inspect(data: &Value, pointer: &str, group: &Value) -> Presence {
    let expected = expected_handler(pointer, group);
    let hits = groups(data, pointer)
        .into_iter()
        .flat_map(candidates)
        .filter_map(|(nested, h)| expected.classify(nested, h));
    let canonical = data.pointer(pointer).and_then(Value::as_array);
    summarize(
        hits,
        canonical.is_some_and(|entries| entries.contains(group)),
    )
}

fn count_hit(count: usize, hit: Presence) -> Result<usize, Presence> {
    match hit {
        Presence::Custom => Ok(count + 1),
        problem => Err(problem),
    }
}

fn summarize(mut hits: impl Iterator<Item = Presence>, canonical: bool) -> Presence {
    match hits.try_fold(0, count_hit) {
        Err(problem) => problem,
        Ok(0) => Presence::Missing,
        Ok(1) if canonical => Presence::Default,
        Ok(1) => Presence::Custom,
        Ok(_) => Presence::Duplicate,
    }
}
