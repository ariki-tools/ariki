//! Replay only the fixed, embedded RFC corpus. No shell input is executed.
use std::{env, path::Path, process::Command, time::Instant};

const NAMES: [&str; 2] = ["current", "shadow"];

fn check(row: usize, result: [&str; 2]) {
    let baseline = result[0].split_whitespace().next().unwrap();
    let expected = match row {
        9 | 11 | 18 | 21 => "deny visited",
        14..=16 => "allow unresolved",
        _ => "allow visited",
    };
    assert_eq!(result[1], expected, "shadow row {row}");
    assert_eq!(
        baseline,
        if row == 18 { "deny" } else { "allow" },
        "baseline row {row}"
    );
}

fn measure(path: &Path, row: usize) -> (String, f64) {
    let mut cmd = Command::new(path);
    cmd.env_clear().arg(row.to_string());
    let start = Instant::now();
    let output = cmd.output().unwrap();
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    assert!(output.status.success() && output.stderr.is_empty());
    (String::from_utf8(output.stdout).unwrap(), elapsed)
}

fn pair(dir: &Path, row: usize, round: usize) -> [f64; 2] {
    let mut replies = [String::new(), String::new()];
    let mut elapsed = [0.0; 2];
    let first = (row + round) % 2;
    for i in [first, 1 - first] {
        (replies[i], elapsed[i]) = measure(&dir.join(NAMES[i]), row);
    }
    check(row, [replies[0].trim(), replies[1].trim()]);
    elapsed
}

fn report(dir: &Path, name: &str, mut series: Vec<f64>) {
    series.sort_by(f64::total_cmp);
    let n = series.len();
    let median = (series[n / 2 - 1] + series[n / 2]) / 2.0;
    let p95 = series[(n * 95).div_ceil(100) - 1];
    let bytes = dir.join(name).metadata().unwrap().len();
    println!("{name} n={n} median={median:.3}ms p95={p95:.3}ms bytes={bytes}");
}

fn main() {
    let exe = env::current_exe().unwrap();
    let dir = exe.parent().unwrap();
    for row in 1..=22 {
        pair(dir, row, 0);
    }
    let mut samples = [Vec::new(), Vec::new()];
    for round in 1..=10 {
        for row in 1..=22 {
            let [current, shadow] = pair(dir, row, round);
            samples[0].push(current);
            samples[1].push(shadow);
        }
    }
    for (name, series) in NAMES.into_iter().zip(samples) {
        report(dir, name, series);
    }
}
