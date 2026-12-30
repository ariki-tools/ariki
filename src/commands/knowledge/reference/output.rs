use super::Finding;
use serde_json::json;

const LIMIT: usize = 25;

fn guidance(reason: &str) -> &'static str {
    match reason {
        "unreadable_reference" => "Choose a readable regular file, not a symlink.",
        "stdin_required" => "Pipe the guide into standard input.",
        "duplicate_id" => "Resolve duplicate IDs in the reference before comparing.",
        "invalid_token" => "Use ASCII identifiers and values of 1 to 128 characters.",
        "invalid_row" => "Use three cells per row: ID, value and description.",
        "no_rows" => "Include a header, separator and at least one data row.",
        _ => super::super::report::guidance(reason),
    }
}

pub(super) fn incomplete(json: bool, source: &str, reason: &str) -> u8 {
    if json {
        println!(
            "{}",
            json!({"schema":1,"scope":"reference_table","version":env!("CARGO_PKG_VERSION"),
            "status":"incomplete","source":source,"reason":reason,"next_action":"check_input",
            "findings":[],"total_findings":null,"truncated":false})
        );
    } else {
        println!("Cannot compare the {source}. {}", guidance(reason));
    }
    2
}

fn print_finding(f: &Finding) {
    match (f.kind, f.line, f.reference_line) {
        ("duplicate", Some(n), _) => println!("Line {n}: repeated ID."),
        (_, Some(n), Some(r)) => println!("Line {n}: value differs from reference line {r}."),
        (_, None, Some(r)) => println!("Missing ID from reference line {r}."),
        (_, Some(n), None) => println!("Line {n}: unexpected ID."),
        _ => unreachable!(),
    }
}

pub(super) fn report(json: bool, expected: usize, findings: &[Finding]) -> u8 {
    let count = findings.len();
    let shown = &findings[..LIMIT.min(count)];
    let (status, reason, next) = if findings.is_empty() {
        ("pass", "values_match", "review_descriptions")
    } else {
        ("mismatch", "rows_differ", "compare_rows")
    };
    if json {
        println!(
            "{}",
            json!({"schema":1,"scope":"reference_table","version":env!("CARGO_PKG_VERSION"),
            "status":status,"reason":reason,"next_action":next,"expected_rows":expected,
            "findings":shown,"total_findings":count,"truncated":count>LIMIT})
        );
    } else {
        println!("Reference table ({expected} IDs): {status}");
        shown.iter().for_each(print_finding);
        println!(
            "Showing {} of {count} differences. Review descriptions separately.",
            shown.len()
        );
    }
    u8::from(count > 0)
}
