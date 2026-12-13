use super::*;

#[test]
fn gitconfig_names_every_hook() {
    let text = gitconfig();
    for (event, name) in HOOKS {
        assert!(text.contains(&format!("[hook \"{name}\"]\n\tevent = {event}")));
    }
}

#[test]
fn reads_git_version() {
    assert!(git_version() >= (2, 0));
}
