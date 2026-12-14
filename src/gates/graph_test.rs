use super::*;
use crate::graph::{available, fixture};

#[test]
fn the_notice_is_shown_once_per_session() {
    if !available() {
        return;
    }
    let lib = "def parse(x):\n    return x\n";
    let app = "from lib import parse\n\ndef main():\n    return parse(1)\n";
    let after = [("lib.py", "def parse(x, strict):\n    return x\n")];
    let dir = fixture::changed(&[("lib.py", lib), ("app.py", app)], &after);
    let (root, files) = (dir.path(), fixture::names(&after));
    let mut cfg = Config::default();
    let first = graph_notice(root, &cfg, "s1", &files).unwrap();
    assert!(first.contains("app.py:4 in main"), "{first}");
    assert_eq!(graph_notice(root, &cfg, "s1", &files), None);
    assert!(graph_notice(root, &cfg, "s2", &files).is_some());
    cfg.checks.graph = false;
    assert_eq!(graph_notice(root, &cfg, "s3", &files), None);
}
