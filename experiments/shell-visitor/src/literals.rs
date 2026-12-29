use super::*;
pub(super) fn literal_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_./".contains(&c))
}

pub(super) fn indirect(name: &str) -> bool {
    const LAUNCHERS: &[&str] = &[
        "sh", "bash", "env", "zsh", "eval", "source", ".", "xargs", "exec", "command", "nohup",
        "timeout", "sudo", "trap", "dash", "ksh", "nice", "setsid", "stdbuf", "builtin", "doas",
        "su", "busybox", "find",
    ];
    name.contains('/') || LAUNCHERS.contains(&name)
}

pub(super) fn literal_redirect(io: &IoRedirect) -> bool {
    match io {
        IoRedirect::File(_, _, IoFileRedirectTarget::Filename(w)) => literal_name(&w.value),
        IoRedirect::File(_, _, IoFileRedirectTarget::Duplicate(w)) => {
            !w.value.is_empty() && w.value.bytes().all(|b| b.is_ascii_digit())
        }
        IoRedirect::File(_, _, IoFileRedirectTarget::Fd(_)) => true,
        _ => false,
    }
}

pub(super) fn unresolved_target(item: &CommandPrefixOrSuffixItem) -> bool {
    use CommandPrefixOrSuffixItem::IoRedirect as Redirect;
    match item {
        Redirect(IoRedirect::HereDocument(_, _)) => false,
        Redirect(io) => !literal_redirect(io),
        _ => false,
    }
}
