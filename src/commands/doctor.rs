//! Keep inventory input separate from interactive repair and approval prompts.
use super::root;
use ariki::wiring::health::compare_codex_inventory;
use std::io::{self, IsTerminal};

pub(crate) fn cmd_codex_inventory() -> Result<u8, String> {
    let input = io::stdin();
    if input.is_terminal() {
        return Err("Pipe one current hooks/list data entry to stdin.".into());
    }
    let lines = compare_codex_inventory(&root()?, input.lock())?;
    println!(
        "Codex inventory hints for the supplied snapshot only. Execution and enforcement unknown."
    );
    if lines.is_empty() {
        println!("No direct Ariki command slots found. Discovery and trust unknown.");
        return Ok(0);
    }
    for line in lines {
        println!("  {line}");
    }
    println!(
        "Review the matching slot in /hooks. A configured timeout does not prove the hook timed out."
    );
    Ok(0)
}

pub(crate) fn cmd_codex_events() -> Result<u8, String> {
    let input = io::stdin();
    if input.is_terminal() {
        return Err("Pipe one Codex inventory and events object to stdin.".into());
    }
    let lines = ariki::wiring::health::diagnose_codex_events(&root()?, input.lock())?;
    println!(
        "Codex reported outcomes. Candidate slots are hints only. Execution identity and enforcement unknown."
    );
    for line in lines {
        println!("  {line}");
    }
    println!("Review failed handlers in /hooks. Keep intentional policy blocks separate.");
    Ok(0)
}

pub(crate) fn cmd_codex_stream() -> Result<u8, String> {
    let input = io::stdin();
    if input.is_terminal() {
        return Err(
            "Pipe a current Codex inventory followed by synchronous hook notifications.".into(),
        );
    }
    let output = io::stdout();
    ariki::wiring::health::follow_codex_hooks(&root()?, input.lock(), output.lock())?;
    Ok(0)
}
