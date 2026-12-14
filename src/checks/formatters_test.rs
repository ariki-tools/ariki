use super::*;

#[test]
fn javascript_is_formatted_only_with_the_projects_formatter() {
    let none = Style::default();
    assert!(formatter("ts", &none).is_none());
    let prettier = Style {
        prettier: true,
        ..Style::default()
    };
    assert_eq!(formatter("ts", &prettier), Some(PRETTIER));
    assert_eq!(formatter("py", &none), Some(RUFF));
    assert!(formatter("md", &none).is_none());
}
