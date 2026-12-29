mod shared;
fn main() {
    shared::measure(|line, cfg| {
        let observed = shell_visitor_experiment::shadow(line, cfg);
        let coverage = if observed.unresolved {
            "unresolved"
        } else {
            "visited"
        };
        (observed.verdict.decision, coverage)
    });
}
