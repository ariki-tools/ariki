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

#[test]
fn shell_is_formatted_only_when_the_project_chose_shfmt() {
    let shfmt = Style {
        shfmt: true,
        ..Style::default()
    };
    assert_eq!(formatter("sh", &shfmt), Some(SHFMT));
    assert_eq!(formatter("bash", &shfmt), Some(SHFMT));
    assert!(formatter("sh", &Style::default()).is_none());
}
