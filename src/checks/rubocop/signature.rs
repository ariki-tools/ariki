//! A diagnostic identity omits absolute line numbers but preserves relative
//! locations and the configured limit of a numeric metric.
use super::Key;
use super::references::{header, normalized};

#[derive(Eq, PartialEq, Hash)]
pub(super) struct Signature<'a> {
    owner: &'a str,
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
            owner: &key.owner,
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
pub(super) fn anchor<'a>(rule: &str, code: &'a [u8], lines: &[&[u8]]) -> &'a [u8] {
    if rule != "Metrics/ParameterLists" {
        return code;
    }
    // Ambiguous headers (e.g. two constructors) keep their full source identity.
    let Some(name) = header(code) else {
        return code;
    };
    let headers = lines.iter().filter_map(|line| header(line));
    let count = headers.filter(|h| *h == name).take(2).count();
    if count == 1 { name } else { code }
}
