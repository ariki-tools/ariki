use super::*;

fn def(name: &str, start: usize, end: usize) -> Def {
    Def {
        name: name.into(),
        file: "a.rs".into(),
        start,
        end,
        signature: String::new(),
    }
}

#[test]
fn a_call_sits_in_the_innermost_function() {
    let found = Scan {
        defs: vec![def("outer", 1, 20), def("inner", 5, 8)],
        calls: vec![],
    };
    assert_eq!(found.within("a.rs", 6), Some("inner"));
    assert_eq!(found.within("a.rs", 12), Some("outer"));
    assert_eq!(found.within("b.rs", 6), None);
    assert_eq!(found.within("a.rs", 30), None);
}

const SOURCES: [(&str, &str); 6] = [
    (
        "a.rs",
        "fn parse(x: u8) -> u8 { helper(x) }\nimpl S { fn run(&self) { self.go(); m::parse(1); parse::<u8>(2); } }\n",
    ),
    (
        "a.py",
        "def parse(x):\n    return helper(x)\n\ndef run(s):\n    s.go(); m.parse(1)\n",
    ),
    (
        "a.go",
        "package a\nfunc Parse(x int) int { return helper(x) }\nfunc (s *S) Run() { s.Go(); m.Parse(1) }\n",
    ),
    (
        "a.ts",
        "function parse(x: number) { return helper(x) }\nconst run = () => { s.go(); m.parse(1) }\n",
    ),
    (
        "b.js",
        "class S { parse(x) { return helper(x) } }\nfunction run() { s.go(); parse(1) }\n",
    ),
    (
        "a.rb",
        "def parse(x)\n  helper(x)\nend\ndef run\n  m.parse(1); self.go()\nend\n",
    ),
];

fn names_in(found: &Scan, file: &str) -> (usize, Vec<String>) {
    let defs = found.defs.iter().filter(|d| d.file == file).count();
    let calls = found.calls.iter().filter(|c| c.file == file);
    (defs, calls.map(|c| c.name.to_lowercase()).collect())
}

#[test]
fn ast_grep_reads_functions_and_calls_in_every_language() {
    if !crate::graph::available() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in SOURCES {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    let found = scan(dir.path(), &crate::graph::fixture::names(&SOURCES));
    for (file, _) in SOURCES {
        let (defs, calls) = names_in(&found, file);
        assert_eq!(defs, 2, "{file}");
        let both = calls.contains(&"helper".into()) && calls.contains(&"parse".into());
        assert!(both, "{file}: {calls:?}");
    }
    let callers = found.callers("parse");
    let in_run = callers.iter().filter(|c| c.file == "a.rs");
    assert_eq!(
        in_run
            .filter(|c| c.within.as_deref() == Some("run"))
            .count(),
        2
    );
}
