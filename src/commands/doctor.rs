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
    }
    for line in lines {
        println!("  {line}");
    }
    Ok(0)
}
