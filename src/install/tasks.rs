//! The project's tasks: an existing justfile is read (and its gaps named), a missing one is
//! written for the repository's ecosystem, so `just test` and `just lint` always mean something.

use crate::project::just;
use std::io;
use std::path::Path;

fn missing_tasks(names: &[String]) -> String {
    let missing: Vec<&str> = ["test", "lint", "fmt"]
        .into_iter()
        .filter(|r| !names.iter().any(|n| n == r))
        .collect();
    if missing.is_empty() {
        return String::new();
    }
    format!(
        "; add {} so ariki and agents can call them",
        missing.join(", ")
    )
}

/// The project's tasks: an existing justfile is read, a missing one is written.
pub(super) fn justfile(root: &Path) -> io::Result<String> {
    if let Some(text) = just::justfile(root) {
        let names = just::recipes(&text);
        let hint = missing_tasks(&names);
        return Ok(format!("kept your justfile ({}){hint}", names.join(", ")));
    }
    std::fs::write(root.join("justfile"), just::generate(root))?;
    let mut tasks: Vec<&str> = just::detect(root).iter().map(|(r, _)| *r).collect();
    tasks.push("ci");
    Ok(format!(
        "wrote justfile (tasks: {}); ariki calls `just test` and `just lint`",
        tasks.join(", ")
    ))
}
