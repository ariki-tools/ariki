use super::*;
use serde_json::json;

fn sample() -> Value {
    json!({"results": [{
        "source": {"path": "/tmp/x/api/Cargo.lock", "type": "lockfile"},
        "packages": [{
            "package": {"name": "smallvec", "version": "1.6.0"},
            "groups": [{"ids": ["RUSTSEC-2021-0003", "GHSA-43w2-9j62-hq99"]}],
            "vulnerabilities": [
                {"id": "RUSTSEC-2021-0003", "summary": "Buffer overflow in SmallVec::insert_many"},
                {"id": "GHSA-43w2-9j62-hq99", "summary": "Buffer overflow"}
            ]
        }]
    }]})
}

#[test]
fn aliases_of_one_advisory_are_one_finding() {
    let found = advisories(&sample(), &["api/Cargo.lock"]);
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].line(),
        "[osv-scanner] api/Cargo.lock: smallvec 1.6.0 RUSTSEC-2021-0003 Buffer overflow in SmallVec::insert_many"
    );
    assert!(advisories(&sample(), &["web/package-lock.json"]).is_empty());
    let nested = advisories(&sample(), &["Cargo.lock", "api/Cargo.lock"]);
    assert_eq!(
        nested[0].file, "api/Cargo.lock",
        "the whole path, not a suffix"
    );
    assert!(advisories(&sample(), &["i/Cargo.lock"]).is_empty());
}

#[test]
fn the_report_is_read_after_what_osv_scanner_logs() {
    let text = format!(
        "Scanning dir ./\nScanned Cargo.lock and found 2 packages\n{}",
        sample()
    );
    assert_eq!(report(&text), sample());
    assert_eq!(report(&sample().to_string()), sample());
    let after = format!("{}\nScanned Cargo.lock and found 2 packages\n", sample());
    assert_eq!(report(&after), sample());
    assert_eq!(report("no json here"), Value::Null);
}
