//! Only show the local limit, independent of client dispatch evidence.
use super::Value;

pub(super) fn timeout(handler: &Value) -> String {
    handler["timeout"]
        .as_u64()
        .filter(|seconds| *seconds > 0)
        .map_or_else(|| "unknown".into(), |seconds| format!("{seconds}s"))
}

pub(super) fn describe(
    label: &str,
    source: &str,
    slot: (usize, usize),
    handler: &Value,
    outcome: &str,
) -> String {
    let (group, index) = slot;
    let limit = timeout(handler);
    format!("Configured timeout {limit} · {label} ({source} {group}/{index}): {outcome}")
}
