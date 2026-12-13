use super::*;

#[test]
fn cap_says_what_it_hid() {
    let text = (1..=5)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        cap(&text, 2),
        "1\n2\n… 3 more lines (run the check yourself for the full list)"
    );
}

#[test]
fn parses_short_format() {
    let kv = parse_kv("score-diff ref:HEAD before:91.69 delta:+0.00 grade:A");
    assert_eq!(kv["delta"], "+0.00");
    assert_eq!(kv["grade"], "A");
}

#[test]
fn missing_program_is_127() {
    assert_eq!(run(&["no-such-program-ariki"], Path::new("."), 5).code, 127);
}
