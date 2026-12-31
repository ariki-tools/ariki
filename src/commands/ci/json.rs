//! Diagnostic details are opt-in so older consumers keep the original schema.
use ariki::{ci, config::Config, gates::Observations, policy};

pub(super) fn report(
    report: &ci::Report,
    cfg: &Config,
    policy: Option<policy::Report>,
    observations: Observations,
    details: bool,
) {
    let mut value = ci::json_report(report, cfg);
    if details {
        value["health_checks"] = serde_json::json!(observations);
    }
    value["policy"] = serde_json::json!(policy);
    println!("{value}");
}

pub(super) fn policy_failure(report: &policy::Report) {
    let value = serde_json::json!({
        "schema_version": 1,
        "status": "failed",
        "policy": report,
        "head": report.head,
        "base": report.base,
        "steps": [],
    });
    println!("{value}");
}
