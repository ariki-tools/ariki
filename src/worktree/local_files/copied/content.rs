//! Read only the inspected length. The caller verifies both sizes again afterwards.
use super::Candidate;
use std::io::Read;

const BLOCK: usize = 16_384;

pub(super) fn same(ours: &Candidate, theirs: &Candidate) -> Option<bool> {
    let mut a = ours.open()?;
    let mut b = theirs.open()?;
    let mut first = [0; BLOCK];
    let mut second = [0; BLOCK];
    let mut remaining = ours.size();
    while remaining > 0 {
        let n = remaining.min(BLOCK as u64) as usize;
        a.read_exact(&mut first[..n]).ok()?;
        b.read_exact(&mut second[..n]).ok()?;
        if first[..n] != second[..n] {
            return Some(false);
        }
        remaining -= n as u64;
    }
    Some(true)
}
