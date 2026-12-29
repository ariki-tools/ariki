// Idle is always first. Keep individual counters to detect resets or wraps
// that a growing total could otherwise conceal.
pub(super) struct Ticks(pub(super) [u64; 8]);

impl Ticks {
    #[cfg(any(target_os = "macos", test))]
    pub(super) fn macos(cores: u32, words: &[u32]) -> Option<Self> {
        if cores == 0 || cores.checked_mul(4)? as usize != words.len() {
            return None;
        }
        let sum = |index| sum_column(words, index);
        Some(Self([sum(2), sum(0), sum(1), sum(3), 0, 0, 0, 0]))
    }

    #[cfg(any(target_os = "linux", test))]
    pub(super) fn linux(line: &str) -> Option<Self> {
        let mut fields = line.split_ascii_whitespace();
        if fields.next()? != "cpu" {
            return None;
        }
        let mut counts = [0; 8];
        for value in &mut counts {
            *value = fields.next()?.parse().ok()?;
        }
        // Guest ticks are already included in user and nice. I/O wait is
        // deliberately excluded from the idle numerator.
        counts.swap(0, 3);
        Some(Self(counts))
    }
}

#[cfg(any(target_os = "macos", test))]
fn sum_column(words: &[u32], index: usize) -> u64 {
    words[index..]
        .iter()
        .step_by(4)
        .copied()
        .map(u64::from)
        .sum()
}
