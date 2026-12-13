use super::*;

#[test]
fn set_value_keeps_the_comment_column() {
    let text = "lint = \"\"                   # before push\nx = 1\n";
    assert_eq!(
        set_value(text, "lint", "just lint"),
        "lint = \"just lint\"          # before push\nx = 1\n"
    );
    assert_eq!(set_value("a = 1\n", "lint", "x"), "a = 1\n");
}
