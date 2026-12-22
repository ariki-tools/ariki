//! Bound interpreter startup cost while keeping diagnostic order deterministic.
use super::Findings;
use std::thread;
use std::time::Instant;

type Report = Result<Findings, &'static str>;

fn collect(res: &mut Findings, file: &str, report: Report) {
    match report {
        Ok(report) => res.extend(report),
        Err(reason) => res.fail(format!("[rubocop] {file}: {reason}")),
    }
}

fn group(res: &mut Findings, files: &[&str], run: &(impl Fn(&str) -> Report + Sync)) {
    thread::scope(|scope| {
        let spawn = |file| scope.spawn(move || run(file));
        let jobs: Vec<_> = files.iter().copied().map(spawn).collect();
        for (file, job) in files.iter().zip(jobs) {
            collect(res, file, job.join().unwrap_or(Err("Worker failed.")));
        }
    });
}

pub(super) fn check(
    res: &mut Findings,
    files: &[&str],
    deadline: Instant,
    run: impl Fn(&str) -> Report + Sync,
) {
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(4);
    for chunk in files.chunks(workers) {
        if Instant::now() >= deadline {
            res.fail("[rubocop] Progressive lint timed out.".into());
            return;
        }
        group(res, chunk, &run);
    }
}

#[cfg(test)]
#[path = "batch_test.rs"]
mod tests;
