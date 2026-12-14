use super::*;
use crate::graph::{available, fixture};

#[test]
fn each_call_left_behind_adds_two_points_and_a_line_of_context() {
    if !available() {
        return;
    }
    let lib = "def parse(x):\n    return x\n";
    let app = "from lib import parse\n\ndef main():\n    return parse(1)\n";
    let after = [("lib.py", "def parse(x, y):\n    return x\n")];
    let dir = fixture::changed(&[("lib.py", lib), ("app.py", app)], &after);
    let (points, why, context) = left_behind(dir.path(), "HEAD").unwrap();
    assert_eq!((points, why.as_str()), (2, "calls left behind: 1"));
    assert!(context.contains("app.py:4 in main"), "{context}");
    std::fs::write(dir.path().join("lib.py"), lib).unwrap();
    assert!(left_behind(dir.path(), "HEAD").is_none());
}
