use super::*;

fn chose(installed: bool, pin: Option<&str>) -> Choice {
    Choice {
        tool: "buf",
        config: Some("buf.yaml".into()),
        pin: pin.map(str::to_string),
        installed,
    }
}

#[test]
fn each_tool_says_what_chose_it_and_whether_it_can_run() {
    assert_eq!(
        line(&chose(true, Some("1.76.0"))),
        "  ✓ buf            buf.yaml · mise 1.76.0"
    );
    assert!(line(&chose(false, None)).starts_with("  ✗ buf            buf.yaml · not installed"));
}

#[test]
fn a_repository_without_choices_says_how_to_make_one() {
    let dir = tempfile::tempdir().unwrap();
    let lines = stack_lines(dir.path());
    assert_eq!(lines.len(), 2);
    assert!(lines[1].contains("none"));
}
