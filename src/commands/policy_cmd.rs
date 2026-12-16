use super::root;
use ariki::policy;
use std::path::PathBuf;

pub(super) fn print_policy(report: &policy::Report) {
    println!("Policy {}", report.policy_sha256);
    for d in &report.checks {
        println!("{} {} ({})", d.id, d.status, d.reason);
    }
}

pub(crate) fn cmd_policy(
    file: PathBuf,
    pin: Option<String>,
    base: Option<String>,
    json: bool,
) -> Result<u8, String> {
    let result = policy::evaluate(&root()?, &file, pin.as_deref(), base.as_deref());
    if json {
        let value = match &result {
            Ok(report) => serde_json::json!(report),
            Err(error) => serde_json::json!({"error":error}),
        };
        println!("{value}");
        return Ok(u8::from(!result.is_ok_and(|r| r.ok())));
    }
    let report = result?;
    print_policy(&report);
    Ok(u8::from(!report.ok()))
}
