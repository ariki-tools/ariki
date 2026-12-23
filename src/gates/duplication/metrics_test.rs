use super::*;

fn metric(lines: usize, total: usize) -> Metrics {
    Metrics {
        duplicated_lines: lines,
        total_code_lines: total,
        duplicate_groups: usize::from(lines > 0),
        duplication_percentage: 100.0 * lines as f64 / total as f64,
    }
}

#[test]
fn a_larger_denominator_cannot_buy_more_copies() {
    let base = metric(24, 200);
    assert!(metric(25, 1000).regression(&base, 5.0).is_err());
    assert!(metric(24, 190).regression(&base, 5.0).is_err());
    assert!(metric(24, 200).regression(&base, 5.0).is_ok());
    assert!(metric(22, 200).regression(&base, 5.0).is_ok());
}

#[test]
fn reaching_the_target_restores_the_ceiling() {
    let base = metric(5, 100);
    assert!(metric(5, 90).regression(&base, 5.0).is_err());
    assert!(metric(0, 100).regression(&base, 5.0).is_ok());
}

#[test]
fn inconsistent_counts_cannot_certify_a_change() {
    let mut data = metric(24, 200);
    assert!(data.consistent());
    data.total_code_lines = 400;
    assert!(!data.consistent());
}
