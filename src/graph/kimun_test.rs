use super::*;
use crate::graph::fixture;

const REPORT: &str = r#"{"structural": {"removed": [
  {"file": "shop/prices.py", "function": "tax",
   "callers": [{"file": "shop/cart.py", "calls": ["prices.tax"], "protection": "none"}]},
  {"file": "shop/old.py", "function": null,
   "callers": [{"file": "shop/x.py", "calls": [], "protection": "none"}]},
  {"file": "shop/prices.py", "function": "unused", "callers": []}
]}}"#;

#[test]
fn removed_functions_still_called_are_read_from_kimuns_report() {
    let found = parse(&format!("warning: shallow clone\n{REPORT}\n"));
    assert_eq!(
        found.len(),
        1,
        "deleted files and uncalled functions are not notices"
    );
    assert_eq!(
        (found[0].name.as_str(), found[0].at.as_str()),
        ("tax", "shop/prices.py")
    );
    let line = crate::graph::caller_line(&found[0].callers[0]);
    assert_eq!(line, "shop/cart.py (prices.tax)");
    assert!(parse("km: no repository").is_empty());
}

const PRICES: &str = "def tax(x):\n    return x\n\ndef total(x):\n    return x\n";
const CART: &str = "from shop.prices import tax\n\ndef cart():\n    return tax(1)\n";

#[test]
fn kimuns_answer_replaces_name_matching_for_what_it_tells() {
    if !which("km") {
        return;
    }
    let before = [
        ("pyproject.toml", "[project]\nname = \"shop\"\n"),
        ("shop/__init__.py", ""),
        ("shop/prices.py", PRICES),
        ("shop/cart.py", CART),
    ];
    let after = [("shop/prices.py", "def total(x):\n    return x\n")];
    let dir = fixture::changed(&before, &after);
    let effects = crate::graph::impact(dir.path(), "HEAD", &fixture::names(&after));
    let removed: Vec<&Effect> = effects.iter().filter(|e| e.name == "tax").collect();
    assert_eq!(removed.len(), 1, "{effects:?}");
    assert_eq!(removed[0].callers[0].calls, ["prices.tax"]);
}

#[test]
fn kimun_knows_a_python_function_moved_to_another_module_still_breaks_its_importers() {
    if !which("km") {
        return;
    }
    let lib = "def helper():\n    return 1\n\ndef keep():\n    return 2\n";
    let tool = "from lib import helper\n\ndef run():\n    return helper()\n";
    let after = [
        ("lib.py", "def keep():\n    return 2\n"),
        ("util.py", "def helper():\n    return 1\n"),
    ];
    let dir = fixture::changed(&[("lib.py", lib), ("tool.py", tool)], &after);
    let effects = crate::graph::impact(dir.path(), "HEAD", &fixture::names(&after));
    let helper = effects
        .iter()
        .find(|e| e.name == "helper")
        .expect("tool.py breaks");
    assert_eq!(helper.callers[0].file, "tool.py");
}
