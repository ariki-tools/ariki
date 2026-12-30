use super::Finding;
use ariki::guard;

fn print_finding(f: &Finding) {
    let location = f.line.map(|n| format!("Line {n}: ")).unwrap_or_default();
    match (f.code, f.expected) {
        (Some(code), Some(value)) => println!(
            "{location}{} {code} (expected {value})",
            f.kind.replace('_', " ")
        ),
        _ => println!("{location}unknown rule"),
    }
}

pub(super) fn guidance(reason: &str) -> &'static str {
    match reason {
        "decisions_match" => {
            "The decisions match. Review the explanations and examples separately."
        }
        "rows_differ" => "Check each rule with ariki explain RULE and correct the table.",
        "invalid_header" => "Start with three column names and a row of dashes separated by pipes.",
        "invalid_row" => {
            "Include a rule ID, a decision (allow, ask or deny) and a description in each row."
        }
        "unsupported_markup" => "Send the table without comments or code fences.",
        "input_too_large" => "The input exceeds 256 KiB. Send only the table.",
        "unreadable_input" => "Check that the input is readable UTF-8.",
        _ => "Pipe one UTF-8 guard table (up to 256 KiB) into ariki knowledge check.",
    }
}

pub(super) fn render(json: bool, status: &str, reason: &str, action: &str, findings: &[Finding]) {
    let total = guard::decisions().count();
    if json {
        println!(
            "{}",
            serde_json::json!({
                "schema":1, "scope":"guard_table", "version":env!("CARGO_PKG_VERSION"),
                "status":status, "reason":reason, "next_action":action,
                "expected_rules":total, "findings":findings
            })
        );
        return;
    }
    println!("Guard table ({total} rules): {status}");
    findings.iter().for_each(print_finding);
    println!("{}", guidance(reason));
}
