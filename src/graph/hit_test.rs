use super::*;
use serde_json::json;

#[test]
fn the_signature_is_the_text_before_the_body() {
    let hit = json!({
        "text": "pub fn run(\n    &self,\n    y: i32,\n) {\n    go();\n}",
        "range": {"byteOffset": {"start": 100}},
        "metaVariables": {"single": {"B": {"range": {"byteOffset": {"start": 137}}}}}
    });
    assert_eq!(signature(&hit), "fn run( &self, y: i32, )");
    let bodiless = json!({"text": "def run(y)\n  go\nend"});
    assert_eq!(signature(&bodiless), "def run(y)");
}

#[test]
fn visibility_is_not_part_of_the_signature() {
    let head = |text: &str| signature(&json!({ "text": text }));
    assert_eq!(head("pub(crate) fn run(x: u8) {"), "fn run(x: u8) {");
    assert_eq!(
        head("pub(in crate::a) async fn run() {"),
        "async fn run() {"
    );
    assert_eq!(
        head("export default function run(a) {"),
        "function run(a) {"
    );
    assert_eq!(head("def publish(x):"), "def publish(x):");
}

#[test]
fn a_line_is_a_function_a_call_or_nothing() {
    let def = r#"{"ruleId":"def","file":"a.py","text":"def f():\n  g()","range":{"start":{"line":2},"end":{"line":3}},"metaVariables":{"single":{"N":{"text":"f"}}}}"#;
    let Some(Found::Def(d)) = read(def) else {
        panic!("a def")
    };
    assert_eq!((d.name.as_str(), d.start, d.end), ("f", 3, 4));
    assert_eq!(d.signature, "def f():");
    let call = r#"{"ruleId":"call","file":"a.py","range":{"start":{"line":3}},"metaVariables":{"single":{"N":{"text":"g"}}}}"#;
    let Some(Found::Call(c)) = read(call) else {
        panic!("a call")
    };
    assert_eq!((c.name.as_str(), c.line), ("g", 4));
    assert!(read("Error: no rules").is_none());
    assert!(read(r#"{"ruleId":"other"}"#).is_none());
}
