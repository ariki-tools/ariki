use super::*;

fn keep(data: &Value, mode: Attribution) -> bool {
    match mode {
        Attribution::Preserve => true,
        Attribution::Client => data.get("attribution").is_none(),
        Attribution::Omit => data.get("includeCoAuthoredBy").is_some(),
    }
}

pub(crate) fn claude(data: &mut Value, mode: Attribution) -> io::Result<()> {
    if keep(data, mode) {
        return Ok(());
    }
    let settings = object(data, "attribution")?
        .as_object_mut()
        .ok_or_else(invalid)?;
    apply(settings, "commit", mode, Value::from(""))?;
    apply(settings, "pr", mode, Value::from(""))?;
    apply(settings, "sessionUrl", mode, Value::Bool(false))?;
    if settings.is_empty() {
        data.as_object_mut()
            .ok_or_else(invalid)?
            .remove("attribution");
    }
    Ok(())
}

fn apply(
    settings: &mut serde_json::Map<String, Value>,
    key: &str,
    mode: Attribution,
    omitted: Value,
) -> io::Result<()> {
    let value = settings.get(key);
    if value.is_some_and(|v| !same_type(v, &omitted)) {
        return Err(invalid());
    }
    match mode {
        Attribution::Omit => {
            settings.entry(key).or_insert(omitted);
        }
        Attribution::Client if value == Some(&omitted) => {
            settings.remove(key);
        }
        _ => {}
    }
    Ok(())
}

fn same_type(value: &Value, expected: &Value) -> bool {
    std::mem::discriminant(value) == std::mem::discriminant(expected)
}
