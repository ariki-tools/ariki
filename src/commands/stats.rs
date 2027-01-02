//! Choose the checkout before reading local telemetry.
use super::{cwd, root};
use ariki::telemetry;
use std::ffi::OsString;
mod history;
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
    /// Count recorded Git checks by phase for the selected checkouts
    #[arg(long, requires = "checkout", conflicts_with = "current_checkout")]
    git_phases: bool,
    /// Exclusive cutoff in Unix seconds (defaults to the current whole second)
    #[arg(long, requires = "git_phases", value_parser = clap::value_parser!(i64).range(0..=253402300799))]
    until: Option<i64>,
    #[arg(long)]
    json: bool,
}

pub(crate) fn cmd_stats(args: StatsArgs) -> Result<u8, String> {
    if args.checkout.is_empty() {
        return history::report(args.days, args.json, args.current_checkout);
    }
    let roots = selection::selected(&args.checkout)?;
    if args.git_phases {
        return phase_report(args, &roots);
    }
    let stats = telemetry::checkout_stats(args.days, &roots).map_err(checkout_error)?;
    display(&stats, args.json, telemetry::render_checkouts)
}

fn phase_report(args: StatsArgs, roots: &[(String, String)]) -> Result<u8, String> {
    if args.days == 0 {
        return Err("Use at least one day for --git-phases.".into());
    }
    let phases = telemetry::git_phases(args.days, args.until, roots).map_err(checkout_error)?;
    display(&phases, args.json, telemetry::GitPhases::render)
}

fn display<T: serde::Serialize>(
    stats: &T,
    json: bool,
    render: fn(&T) -> String,
) -> Result<u8, String> {
    let text = if json {
        serde_json::to_string_pretty(stats).map_err(|_| "Cannot format statistics.")?
    } else {
        render(stats)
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
