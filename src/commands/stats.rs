//! Choose the checkout before reading local telemetry.
use super::{cwd, root};
use ariki::telemetry;

fn checkout_key() -> Result<String, String> {
    let path = root()?;
    // Git output is trimmed. Never attribute a checkout ending in whitespace to its sibling.
    if !cwd().starts_with(&path) {
        return Err("Cannot verify the current checkout path".into());
    }
    path.into_os_string()
        .into_string()
        .map_err(|_| "Checkout path is not UTF-8".into())
}

pub(crate) fn cmd_stats(days: u32, json: bool, current_checkout: bool) -> Result<u8, String> {
    let repo = current_checkout.then(checkout_key).transpose()?;
    let stats = telemetry::stats_for(days, repo.as_deref()).map_err(|e| match e {
        rusqlite::Error::InvalidPath(_) => "Cannot verify telemetry storage. Use an absolute directory outside Git with no links or shared write access. Check the owner and permissions of ariki.db and its SQLite companions.".to_string(),
        _ => e.to_string(),
    })?;
    let text = if json {
        serde_json::to_string_pretty(&stats).map_err(|e| e.to_string())?
    } else {
        telemetry::render(&stats)
    };
    println!("{text}");
    Ok(0)
}
