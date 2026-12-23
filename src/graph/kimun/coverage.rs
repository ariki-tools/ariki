//! Decide when Kimün has enough information to replace name matching.
use super::{Value, text};

/// Why kimün did not narrow a file and yet read its functions: what it reports removed
/// there stands. A file it did not read (another language, a new file, no lines known) is
/// left to name matching. kimün 0.54 and later names the cause as a stable code.
const READ: [&str; 5] = ["deleted", "outside", "compile_time", "unread", "routes"];

/// The same causes in the words of older kimün releases, which gave no code.
const READ_WORDS: [&str; 5] = [
    "deleted",
    "is outside every function",
    "read when the module compiles",
    "which no function reads",
    "read when the router compiles",
];

/// A changed file kimün read the functions of: narrowed, or for a cause that still read them.
pub(super) fn covered(n: &Value) -> Option<String> {
    let read = match (n["cause"].as_str(), n["reason"].as_str()) {
        (Some(cause), _) => READ.contains(&cause),
        (None, Some(reason)) => READ_WORDS.iter().any(|known| reason.ends_with(known)),
        (None, None) => true,
    };
    read.then(|| text(&n["file"]))
}
