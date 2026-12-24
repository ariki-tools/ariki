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

#[derive(PartialEq)]
enum Position {
    Flat,
    Nested,
    Malformed,
}

fn candidates(group: &Value) -> impl Iterator<Item = (Position, &Value)> {
    let malformed = group["hooks"]
        .as_object()
        .map(|_| (Position::Malformed, &group["hooks"]));
    std::iter::once((Position::Flat, group))
        .chain(malformed)
        .chain(
            group["hooks"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|h| (Position::Nested, h)),
        )
}

pub(super) fn inspect(data: &Value, pointer: &str, group: &Value) -> Presence {
    if invalid_container(data, pointer) {
        return Presence::Invalid;
    }
    let expected = expected_handler(pointer, group);
    let hits = groups(data, pointer)
        .into_iter()
        .flat_map(candidates)
        .filter_map(|(position, h)| expected.classify(position, h));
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

fn invalid_container(data: &Value, pointer: &str) -> bool {
    let (block, _) = pointer.rsplit_once('/').expect("built-in event pointer");
    let malformed = data.pointer(block).is_some_and(|value| !value.is_object());
    malformed || data.pointer(pointer).is_some_and(|value| !value.is_array())
}
