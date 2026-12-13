//! The gates on demand: `check`, `push-check`, `review`.

use super::{code, load, root};
use ariki::adapters::Agent;
use ariki::gates;
use ariki::review::{self, Tier};

pub(crate) fn cmd_check(stage: bool) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let res = if stage {
        gates::pre_commit(&root, &cfg)
    } else {
        gates::working_changes(&root, &cfg)
    };
    println!(
        "{}",
        gates::render(if stage { "stage" } else { "change" }, &res, 200)
    );
    Ok(code(res.ok()))
}

pub(crate) fn cmd_push_check(base: Option<String>) -> Result<u8, String> {
    let root = root()?;
    let base = base.unwrap_or_else(|| gates::push_base(&root, &[]));
    let res = gates::pre_push(&root, &load(&root)?, &base);
    println!(
        "{}",
        gates::render(&format!("push (base {base})"), &res, 200)
    );
    Ok(code(res.ok()))
}

pub(crate) fn cmd_review(
    base: Option<String>,
    tier: Option<Tier>,
    agents: Vec<Agent>,
) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let base = base.unwrap_or_else(|| gates::push_base(&root, &[]));
    let (ok, report) = review::run_review(
        &root,
        &base,
        &cfg,
        tier,
        (!agents.is_empty()).then_some(agents),
    );
    println!("{report}");
    Ok(code(ok))
}
