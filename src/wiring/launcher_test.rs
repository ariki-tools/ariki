use super::ambiguous;
use crate::wiring::health::direct;

const TARGET: &str = "ariki hook codex stop";

#[test]
fn literal_quotes_preserve_direct_registration() {
    for command in [
        TARGET,
        " '/opt/my tools/ariki' hook codex stop ",
        r#""/opt/my tools/ariki" hook codex stop"#,
        r#""ariki" hook codex stop"#,
        r#""/opt/my hook tools/ariki" hook codex stop"#,
    ] {
        assert_eq!(direct(command), TARGET, "{command}");
    }
}

#[test]
fn wrappers_and_expansions_require_review() {
    for command in [
        "env A=1 /opt/ariki hook codex stop",
        "RUST_LOG=debug ariki hook codex stop",
        "exec ariki hook codex stop",
        "ariki  hook codex  stop",
        "ariki\thook codex stop",
        "ariki hook codex stop --extra",
        "ariki hook codex stop>/dev/null",
        "ariki hook codex stop || fallback",
        "echo ready && ariki hook codex stop",
        "sh -c 'ariki hook codex stop'",
        r#"bash -lc "exec /opt/ariki hook codex stop""#,
        "$(command -v ariki) hook codex stop",
        "$HOME/.cargo/bin/ariki hook codex stop",
        "${ARIKI_BIN:-/opt/ariki} hook codex stop",
        "$(command -v ariki || echo /opt/ariki) hook codex stop",
        r#""$(command -v ariki || echo /opt/ariki)" hook codex stop"#,
        "time ariki hook codex stop",
        "xargs ariki hook codex stop",
        r#""$ARIKI_BIN" hook codex stop"#,
        r#""/opt/$TOOLCHAIN/ariki" hook codex stop"#,
        r#""/tools/$(choose)/ariki" hook codex stop"#,
        "echo $(ariki hook codex stop)",
        "echo `ariki hook codex stop`",
        "`command -v ariki` hook codex stop",
    ] {
        assert_ne!(direct(command), TARGET, "{command}");
        assert!(ambiguous(command, TARGET), "{command}");
    }
}

#[test]
fn mentions_and_unrelated_invocations_do_not_block_installation() {
    for command in [
        "echo ariki hook codex stop",
        "echo $(date) hook codex stop",
        "sh -c 'echo ariki hook codex stop'",
        "env RUST_LOG=debug echo ariki hook codex stop",
        "/bin/echo 'ariki hook codex stop'",
        "printf '%s' 'ariki hook codex stop'",
        "env A=1 other hook codex stop",
        "other-ariki hook codex stop",
        "$HOME/bin/other hook codex stop",
        "ariki hook codex stop-extra",
        "sh -c 'ariki hook claude stop'",
        "ariki hook codex pre-tool",
    ] {
        assert!(!ambiguous(command, TARGET), "{command}");
    }
}
