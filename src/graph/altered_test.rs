use super::*;

fn def(name: &str, signature: &str) -> Def {
    Def {
        name: name.into(),
        file: "a.py".into(),
        start: 1,
        end: 3,
        signature: signature.into(),
    }
}

fn change(name: &str, kind: Kind) -> Altered {
    Altered {
        name: name.into(),
        kind,
        at: "a.py:1".into(),
    }
}

#[test]
fn removed_and_resigned_functions_are_altered_and_bodies_are_not() {
    let before = [
        def("keep", "def keep(x):"),
        def("gone", "def gone():"),
        def("grow", "def grow(x):"),
    ];
    let after = [
        def("keep", "def keep(x):"),
        def("grow", "def grow(x, y):"),
        def("fresh", "def fresh():"),
    ];
    let expected = [
        change("gone", Kind::Removed),
        change("grow", Kind::Signature),
    ];
    assert_eq!(altered(&before, &after), expected);
}
