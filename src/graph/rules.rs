//! The ast-grep rules the graph reads code with (`templates/graph-rules.yml`), and the files
//! they can read.

use std::path::Path;

const RULES: &str = include_str!("../../templates/graph-rules.yml");

/// The languages the rules read, by file extension.
pub const EXTS: [&str; 10] = [
    "rs", "py", "go", "ts", "tsx", "js", "jsx", "mjs", "cjs", "rb",
];

pub fn supported(file: &str) -> bool {
    let ext = Path::new(file).extension().and_then(|e| e.to_str());
    ext.is_some_and(|e| EXTS.contains(&e))
}

fn retarget(doc: &str, lang: &str) -> String {
    doc.replace("language: typescript", &format!("language: {lang}"))
}

/// The rules, with the typescript pair copied for tsx and javascript.
pub fn rules() -> String {
    let docs: Vec<&str> = RULES.trim_end().split("\n---\n").collect();
    let ts = docs.iter().filter(|d| d.contains("language: typescript"));
    let mut all: Vec<String> = docs.iter().map(|d| d.to_string()).collect();
    for lang in ["tsx", "javascript"] {
        all.extend(ts.clone().map(|d| retarget(d, lang)));
    }
    all.join("\n---\n")
}

#[cfg(test)]
#[path = "rules_test.rs"]
mod tests;
