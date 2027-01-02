use super::{GitPhases, PHASES};
use std::fmt::Write;

impl GitPhases {
    pub fn render(&self) -> String {
        let mut text = format!(
            "Recorded Git checks · Unix seconds [{}, {})\n",
            self.since, self.until
        );
        for entry in &self.checkouts {
            append(&mut text, entry);
        }
        text.push_str("These counts cannot confirm whether a commit or push succeeded.");
        text
    }
}

fn append(text: &mut String, entry: &super::Totals) {
    if entry.git_events == 0 {
        let _ = writeln!(text, "{}: No recorded Git events", entry.alias);
        return;
    }
    let _ = writeln!(text, "{}: {} recorded", entry.alias, entry.git_events);
    for phase in PHASES {
        let counts = &entry.git_by_event[phase];
        let _ = writeln!(
            text,
            "  {phase:<12} ok {}  fail {}  unknown {}",
            counts.ok, counts.fail, counts.unknown
        );
    }
}
