use super::*;

#[test]
fn trivy_reads_containers_infrastructure_and_lockfiles() {
    for file in [
        "Dockerfile",
        "deploy/Dockerfile.api",
        "infra/main.tf",
        "k8s/app.yaml",
        "web/bun.lock",
        "Cargo.lock",
    ] {
        assert!(scanned(file), "{file}");
    }
    for file in ["src/main.rs", ".github/workflows/ci.yml", "README.md"] {
        assert!(!scanned(file), "{file}");
    }
}

#[test]
fn only_findings_in_changed_files_are_kept() {
    let dockerfile = "Dockerfile".to_string();
    let report =
        "[trivy] Dockerfile:3: HIGH DS-0002 root\n[trivy] old/Dockerfile:1: HIGH DS-0002 root";
    assert_eq!(
        about(report, &[&dockerfile]).unwrap(),
        "[trivy] Dockerfile:3: HIGH DS-0002 root"
    );
    assert!(about("[trivy] other.tf:1: HIGH x", &[&dockerfile]).is_none());
}

#[test]
fn the_compromised_releases_are_refused() {
    assert_eq!(
        bad_version("Version: 0.69.4\nVulnerability DB:").as_deref(),
        Some("0.69.4")
    );
    assert!(bad_version("Version: 0.69.3").is_none());
    assert!(bad_version("Version: 0.77.0").is_none());
}
