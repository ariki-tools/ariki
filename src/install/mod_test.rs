use super::*;

#[test]
fn keeps_the_users_status_line() {
    assert_eq!(statusline_command("ariki", None, false), "ariki statusline");
    assert_eq!(
        statusline_command("ariki", Some("~/bin/my line"), false),
        "ariki statusline --with '~/bin/my line'"
    );
    assert_eq!(
        statusline_command("ariki", Some("echo 'hi'"), false),
        r#"ariki statusline --with 'echo '\''hi'\'''"#
    );
    assert_eq!(
        statusline_command("ariki", Some("~/bin/mine"), true),
        "ariki statusline"
    );
    assert_eq!(
        statusline_command("ariki", Some("/x/ariki statusline --with 'a'"), false),
        "ariki statusline --with 'a'"
    );
}
