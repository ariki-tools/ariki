//! Choose the checkout before reading local telemetry.
use super::{cwd, root};
use ariki::telemetry;
use std::ffi::OsString;
mod selection;

#[derive(clap::Args)]
pub(crate) struct StatsArgs {
    /// Include only rows recorded under this Git worktree's exact root path
    #[arg(long, conflicts_with = "checkout")]
    current_checkout: bool,
    /// Compare local event counts by Git root. Repeat for each checkout. Labels are public.
    #[arg(long, value_name = "LABEL=PATH")]
    checkout: Vec<OsString>,
    #[arg(long, default_value_t = 7)]
    days: u32,
    #[arg(long)]
    json: bool,
}

pub(crate) fn cmd_stats(args: StatsArgs) -> Result<u8, String> {
    if args.checkout.is_empty() {
        return history(args.days, args.json, args.current_checkout);
    }
    let roots = selection::selected(&args.checkout)?;
    let stats = telemetry::checkout_stats(args.days, &roots).map_err(checkout_error)?;
    let text = if args.json {
        serde_json::to_string_pretty(&stats).map_err(|_| "Cannot format checkout statistics.")?
    } else {
        telemetry::render_checkouts(&stats)
    };
    println!("{text}");
    Ok(0)
}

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

fn history(days: u32, json: bool, current_checkout: bool) -> Result<u8, String> {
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

fn checkout_error(error: rusqlite::Error) -> &'static str {
    use rusqlite::{Error, ErrorCode};
    match error {
        Error::InvalidPath(_) => {
            "Cannot verify local history. Check that ariki.db exists, is private and has no links."
        }
        Error::InvalidQuery => {
            "Cannot verify the database format. Checkout reports require a rollback journal. Keep any WAL files intact."
        }
        _ if matches!(
            error.sqlite_error_code(),
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
        ) =>
        {
            "Local history is busy. Retry after the writer finishes."
        }
        _ => "Cannot read local history. Check database access and the events schema.",
    }
}
