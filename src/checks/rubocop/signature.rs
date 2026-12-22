//! A diagnostic identity omits absolute line numbers but preserves relative
//! locations and the configured limit of a numeric metric.
use super::Key;

fn relative_reference(message: &str, line: usize) -> Option<String> {
    let (label, number) = message.strip_suffix('.')?.rsplit_once(" on line ")?;
    let offset = number.parse::<isize>().ok()?.checked_sub(line as isize)?;
    Some(format!("{label} at relative line {offset:+}"))
}

fn normalized(key: &Key, message: &str) -> String {
    if key.rule == "Layout/MultilineMethodCallIndentation"
        && let Some(relative) = relative_reference(message, key.line)
    {
        return relative;
    }
    message.to_string()
}

#[derive(Eq, PartialEq, Hash)]
pub(super) struct Signature<'a> {
    rule: &'a str,
    severity: &'a str,
    column: usize,
    code: &'a str,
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
            code: &key.code,
            message: normalized(key, message),
            limit,
        },
        value,
    )
}
