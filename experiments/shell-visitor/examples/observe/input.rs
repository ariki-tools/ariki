use ariki::adapters::Agent;
use serde_json::{Value, json};

pub fn event(agent: Agent, line: &str) -> Value {
    match agent {
        Agent::Claude => json!({"tool_name":"Bash","tool_input":{"command":line}}),
        Agent::Codex => json!({"tool_name":"exec_command","tool_input":{"cmd":line}}),
        Agent::Cursor => json!({"command":line}),
        Agent::Agy => json!({"toolCall":{"name":"run_command","args":{"CommandLine":line}}}),
    }
}

pub const PROMPTS: [&str; 3] = [
    "sudo example",
    "sudo example; inspect",
    "sudo example; a | b | c",
];

pub const QUOTED: [&str; 3] = [
    "echo '$(inspect)'",
    "cat <<'END'\n$(inspect)\nEND\n",
    "echo 'build && inspect'",
];

pub fn samples() -> Vec<(String, bool)> {
    let rows: Value =
        serde_json::from_str(include_str!("../../../../docs/rfcs/0011-shell-cases.json")).unwrap();
    let mut cases: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(sample)
        .collect();
    cases.extend(PROMPTS.map(|line| (line.to_owned(), false)));
    cases.extend(QUOTED.map(|line| (line.to_owned(), true)));
    cases
}

fn sample((index, row): (usize, &Value)) -> (String, bool) {
    assert_eq!(row["id"], index + 1);
    // The independent RFC asks on build, but this replay only denies inspect.
    let negative = match row["verdict"].as_str() {
        Some("allow" | "ask") => true,
        Some("deny" | "unknown") => false,
        _ => panic!("unrecognized RFC label"),
    };
    (row["input"].as_str().unwrap().to_owned(), negative)
}
