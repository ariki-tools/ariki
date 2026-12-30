use super::*;
use serde_json::json;

#[test]
fn only_a_complete_empty_report_qualifies() {
    let clean = json!({"command":"lint", "diagnostics":[], "summary":{
        "changed":0,"unchanged":0,"skipped":0,"errors":0,"warnings":0,
        "infos":0,"diagnosticsNotPrinted":0
    }});
    let probe = |code, report: &Value| {
        empty_batch(Output {
            code,
            text: report.to_string(),
        })
    };
    assert!(probe(0, &clean));
    assert!(!probe(1, &clean));
    assert!(!probe(0, &Value::Null));
    for field in clean["summary"].as_object().unwrap().keys() {
        let mut report = clean.clone();
        report["summary"][field] = json!(1);
        assert!(!probe(0, &report));
        report["summary"][field] = Value::Null;
        assert!(!probe(0, &report));
    }
    let mut report = clean;
    report["diagnostics"] = json!([{"category":"internalError/io"}]);
    assert!(!probe(0, &report));
}

#[test]
fn biome_respects_exclusions_but_reports_bad_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let version = crate::util::run(&["biome", "--version"], root, 10);
    if !version.ok() || !version.text.contains("Version: 2.") {
        eprintln!("Real CLI integration requires Biome 2 on PATH");
        return;
    }
    std::fs::write(
        root.join("biome.json"),
        r#"{"files":{"includes":["**","!!generated.ts"],"maxSize":128}}"#,
    )
    .unwrap();
    for file in ["generated.ts", "broken.ts"] {
        std::fs::write(root.join(file), "let = ;").unwrap();
    }
    std::fs::write(root.join("large.ts"), "x".repeat(256)).unwrap();
    let check = |paths: &[&str]| {
        super::super::run_tool(
            root,
            root,
            ("biome", &["biome", "lint", "--max-diagnostics=20"]),
            paths,
        )
    };
    assert!(check(&["generated.ts"]).ok());
    for file in ["broken.ts", "missing.ts", "large.ts"] {
        assert!(!check(&["generated.ts", file]).ok(), "{file}");
    }
}

#[test]
fn probe_only_after_unmatched_and_keep_the_original_diagnostic_on_failure() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("probe"), r#"#!/bin/sh
if [ "$2" != --reporter=json ]; then
    echo 'No files were processed in the specified paths.'
    exit 1
fi
[ "$3" = --no-errors-on-unmatched ] || exit 2
[ "$1" = generated.ts ] || exit 3
echo '{"command":"lint","diagnostics":[],"summary":{"changed":0,"unchanged":0,"skipped":0,"errors":0,"warnings":0,"infos":0,"diagnosticsNotPrinted":0}}'
"#).unwrap();
    let check =
        |path: &str| super::super::run_tool(root, root, ("biome", &["sh", "probe"]), &[path]);
    let excluded = check("generated.ts");
    assert!(excluded.ok());
    assert_eq!(excluded.notes.len(), 1);
    assert_eq!(
        check("missing.ts").problems,
        ["[biome] No files were processed in the specified paths."]
    );
}
