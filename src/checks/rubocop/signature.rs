//! A diagnostic identity omits absolute line numbers but preserves relative
//! locations and the configured limit of a numeric metric.
use super::Key;

use super::references::normalized;

fn anchor(key: &Key) -> &[u8] {
    if key.rule == "Metrics/ParameterLists" && key.code.trim_ascii_start().starts_with(b"def ") {
        return key.code.split(|b| *b == b'(').next().unwrap_or_default();
    }
    &key.code
}

#[derive(Eq, PartialEq, Hash)]
pub(super) struct Signature<'a> {
    rule: &'a str,
    severity: &'a str,
    column: usize,
    code: &'a [u8],
    message: String,
    limit: &'a str,
}

fn metric(message: &str) -> Option<(&str, &str, f64)> {
    let (label, values) = message.strip_suffix(']')?.rsplit_once(" [")?;
    let (observed, limit) = values.rsplit_once('/')?;
    let value = observed.split_whitespace().last()?.parse::<f64>().ok()?;
    value.is_finite().then_some((label, limit, value))
}

fn detail(key: &Key) -> (&str, &str, f64) {
    if key.rule.starts_with("Metrics/")
        && let Some(value) = metric(&key.message)
    {
        return value;
    }
    (&key.message, "", 0.0)
}

pub(super) fn signature(key: &Key) -> (Signature<'_>, f64) {
    let (message, limit, value) = detail(key);
    (
        Signature {
            rule: &key.rule,
            severity: &key.severity,
            column: key.column,
            code: anchor(key),
            message: normalized(key, message),
            limit,
        },
        value,
    )
}
