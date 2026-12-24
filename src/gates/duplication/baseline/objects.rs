//! Read raw Git blobs. No checkout filters, links or submodule traversal.
use std::fs::{File, create_dir_all};
use std::io::{self, BufRead, Read};
use std::path::{Component, Path};

fn safe(component: Component<'_>) -> bool {
    let Component::Normal(name) = component else {
        return false;
    };
    !name.eq_ignore_ascii_case(".git")
}

pub(super) fn entry(record: &str) -> io::Result<Option<(&str, &Path)>> {
    let (info, name) = record.split_once('\t').ok_or(io::ErrorKind::InvalidData)?;
    let mut fields = info.split_whitespace();
    if !matches!(fields.next(), Some("100644" | "100755")) {
        return Ok(None);
    }
    let oid = fields.nth(1).ok_or(io::ErrorKind::InvalidData)?;
    let path = Path::new(name);
    if !path.components().all(safe) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(Some((oid, path)))
}

pub(super) fn blob(reader: &mut impl BufRead, oid: &str, path: &Path) -> io::Result<()> {
    let mut header = String::new();
    reader.read_line(&mut header)?;
    let size = header
        .trim_end()
        .strip_prefix(&format!("{oid} blob "))
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or(io::ErrorKind::InvalidData)?;
    create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    let copied = io::copy(&mut reader.take(size), &mut File::create_new(path)?)?;
    let mut end = [0];
    reader.read_exact(&mut end)?;
    if copied != size || end[0] != b'\n' {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "objects_test.rs"]
mod tests;
