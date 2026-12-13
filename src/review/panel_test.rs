use super::*;

#[test]
fn counts_severities_and_blocks_at_threshold() {
    let sev = severities("HIGH a.py:1 — x — y\n- CRITICAL b.py:2 — z — w\nnot a finding");
    assert_eq!(sev, vec![("CRITICAL", 1), ("HIGH", 1)]);
    assert!(blocking(&sev, "critical"));
    assert!(!blocking(&[("HIGH", 2)], "critical"));
    assert!(blocking(&[("HIGH", 2)], "high"));
}

#[test]
fn commands_are_read_only() {
    let cmd = command(Agent::Claude, "haiku", "p");
    assert!(cmd.windows(2).any(|w| w == ["--permission-mode", "plan"]));
    assert!(cmd.ends_with(&["--model".to_string(), "haiku".to_string()]));
    assert_eq!(
        command(Agent::Codex, "m", "p")[2..4],
        ["--sandbox", "read-only"]
    );
}

#[test]
fn verdicts() {
    let answer = |code, text: &str| Answer {
        agent: Agent::Claude,
        code,
        text: text.into(),
        secs: 0.0,
    };
    assert_eq!(verdict(&answer(0, "LGTM"), &[]), "LGTM");
    assert_eq!(verdict(&answer(1, ""), &[]), "error (exit 1)");
    assert_eq!(verdict(&answer(0, "x"), &[("HIGH", 2)]), "2 HIGH");
}
