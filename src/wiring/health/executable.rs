//! Recognize literal executable paths only. Never invoke a shell.
use std::{os::unix::fs::PermissionsExt, path::Path};

mod literal;
use literal::{first_word, unquote};

pub(super) use literal::simple_path;

fn executable(command: &str) -> Option<&Path> {
    simple_path(first_word(command.trim())?)
}

fn hook_args(command: &str) -> Option<&str> {
    let program = first_word(command)?;
    let args = command[program.len()..].strip_prefix(" hook ")?;
    let absolute = simple_path(program).is_some_and(|path| path.ends_with("ariki"));
    (absolute || unquote(program) == "ariki").then_some(args)
}

pub(crate) fn direct(command: &str) -> String {
    let command = command.trim();
    match hook_args(command) {
        Some(args) => format!("ariki hook {args}"),
        None => command.to_owned(),
    }
}

pub(super) fn unavailable(command: &str) -> bool {
    executable(command).is_some_and(|path| !is_executable(path))
}

fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
