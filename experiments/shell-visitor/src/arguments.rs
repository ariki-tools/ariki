use super::*;
use CommandPrefixOrSuffixItem as Item;
fn argument(item: &Item) -> Option<Result<&Word, Stop>> {
    match item {
        Item::Word(w) => Some(Ok(w)),
        Item::IoRedirect(IoRedirect::HereDocument(_, _)) => None,
        Item::IoRedirect(io) if literal_redirect(io) => None,
        _ => Some(Err(Stop::Unsupported)),
    }
}
pub(super) fn child(args: Vec<&Word>) -> Result<&Word, Stop> {
    let words = args.iter().map(|w| w.value.as_str()).collect::<Vec<_>>();
    let index = child_index(&words)?;
    Ok(args[index])
}
fn child_index(words: &[&str]) -> Result<usize, Stop> {
    match words {
        ["run", "--resource", "tests", "--", _, ..] => Ok(4),
        ["run", "--resource=tests", "--", _, ..] => Ok(3),
        _ => Err(Stop::Unsupported),
    }
}
fn known_prefix(item: &Item) -> bool {
    let Item::AssignmentWord(_, word) = item else {
        return false;
    };
    !word.value.contains(['$', '`', '<', '>'])
}
pub(super) fn unknown_prefix(c: &SimpleCommand) -> bool {
    c.prefix
        .iter()
        .flat_map(|p| &p.0)
        .any(|item| !known_prefix(item))
}
pub(super) fn arguments(c: &SimpleCommand) -> Result<Vec<&Word>, Stop> {
    c.suffix
        .iter()
        .flat_map(|s| &s.0)
        .filter_map(argument)
        .collect()
}

#[test]
fn incomplete_wrapper_has_no_child() {
    for words in [
        &["run", "--resource=tests", "--"][..],
        &["run", "--resource", "tests", "inspect"],
        &["run", "--resource=other", "--", "inspect"],
    ] {
        assert_eq!(child_index(words), Err(Stop::Unsupported));
    }
}
