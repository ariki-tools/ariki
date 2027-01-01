//! Analysis status for explicit caller queries. Never turn an unreadable batch into zero calls.
mod batch;
mod report;
mod selection;
mod stream;
pub use report::{CallerReport, Status};
use std::path::Path;

/// Counts describe the batches we could read, never resolved dependencies.
pub fn caller_report(root: &Path, name: &str) -> CallerReport {
    let Some(files) = selection::files(root, name) else {
        return CallerReport::unavailable(0);
    };
    let chunks = files.chunks(400);
    let mut report = CallerReport::unavailable(chunks.len());
    if !super::available() {
        return report;
    }
    let rules = super::rules::rules();
    for chunk in chunks {
        if let Some(scan) = batch::read(root, chunk, &rules) {
            report.include(scan, name);
        }
    }
    report.finish()
}
