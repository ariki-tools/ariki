//! Keep stdout to a single JSON document when requested.
use super::CiArgs;
use ariki::{ci, config::Config, policy};
use std::path::Path;

pub(super) fn policy(policy: Option<&policy::Report>, json: bool) -> bool {
    let Some(report) = policy else { return true };
    if !json {
        crate::commands::policy_cmd::print_policy(report);
    } else if !report.ok() {
        println!(
            "{}",
            serde_json::json!({"schema_version":1,"status":"failed","policy":report,"head":report.head,"base":report.base,"steps":[]})
        );
    }
    report.ok()
}

pub(super) fn finish(
    root: &Path,
    cfg: &Config,
    report: ci::Report,
    policy: Option<policy::Report>,
    args: CiArgs,
) -> Result<u8, String> {
    if args.json {
        let mut value = ci::json_report(&report, cfg);
        value["policy"] = serde_json::json!(policy);
        println!("{value}");
    } else {
        println!("{}", ci::render(&report));
    }
    if report.failed() {
        return Ok(1);
    }
    if args.signoff {
        publish(root, &cfg.ci.status_context, &report, args.json)?;
    }
    Ok(u8::from(args.strict && !report.ok()))
}

fn publish(root: &Path, context: &str, report: &ci::Report, json: bool) -> Result<(), String> {
    if !report.ok() {
        return Err(
            "cannot sign off incomplete CI. Install the unavailable tools and rerun ariki ci."
                .into(),
        );
    }
    let description = format!("ariki ci: {} checks passed", report.steps.len());
    let message = ci::signoff(root, context, &report.head, &description)?;
    if json {
        eprintln!("{message}");
    } else {
        println!("{message}");
    }
    Ok(())
}
