//! Read a policy and verify the files it names before executing checks.
use super::{Check, Failure, Policy, Provider};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
fn outside(root: &Path, path: &Path) -> Result<PathBuf, Failure> {
    if !path.is_absolute()
        || path.starts_with(root)
        || path
            .components()
            .any(|c| c == std::path::Component::ParentDir)
    {
        return Err("unsafe_path");
    }
    let resolved = path.canonicalize().map_err(|_| "missing_file")?;
    if resolved.starts_with(root) || !resolved.is_file() {
        return Err("unsafe_path");
    }
    Ok(resolved)
}

pub(super) fn verify(root: &Path, path: &Path, expected: &str) -> Result<PathBuf, Failure> {
    let path = outside(root, path)?;
    let mut file = File::open(&path).map_err(|_| "unreadable_file")?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash).map_err(|_| "unreadable_file")?;
    if format!("{:x}", hash.finalize()) != expected {
        return Err("digest_mismatch");
    }
    Ok(path)
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

fn valid_id(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

fn valid_rules(check: &Check) -> bool {
    match (check.provider, &check.rules, &check.rules_sha256) {
        (Provider::External, None, None) => true,
        (Provider::Gitleaks, Some(_), Some(pin)) => valid_digest(pin),
        _ => false,
    }
}

fn valid(check: &Check) -> bool {
    valid_id(&check.id)
        && valid_rules(check)
        && valid_digest(&check.sha256)
        && (1..=600).contains(&check.timeout_seconds)
}

pub(super) fn load(
    root: &Path,
    file: &Path,
    pin: Option<&str>,
) -> Result<(Policy, String), Failure> {
    let mut bytes = Vec::new();
    File::open(outside(root, file)?)
        .and_then(|f| f.take(65537).read_to_end(&mut bytes))
        .map_err(|_| "cannot read policy")?;
    if bytes.len() > 65536 {
        return Err("policy exceeds 64 KiB");
    }
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if pin.is_some_and(|p| p != digest) {
        return Err("policy digest mismatch");
    }
    let policy: Policy =
        toml::from_str(std::str::from_utf8(&bytes).map_err(|_| "invalid policy encoding")?)
            .map_err(|_| "invalid policy schema")?;
    validate(&policy)?;
    Ok((policy, digest))
}

fn validate(policy: &Policy) -> Result<(), Failure> {
    let mut ids = std::collections::HashSet::new();
    if policy.schema != 1
        || !(1..=32).contains(&policy.checks.len())
        || !policy.checks.iter().all(|c| valid(c) && ids.insert(&c.id))
    {
        return Err("invalid policy requirements");
    }
    Ok(())
}
