use super::*;

#[test]
fn render_caps_lines() {
    let res = Findings {
        problems: (0..10).map(|n| n.to_string()).collect(),
        ..Findings::default()
    };
    let out = render("stage", &res, 3);
    assert!(out.starts_with("ariki stage: FAILED"));
    assert!(out.ends_with("… 8 more lines"));
}
