mod shared;
fn main() {
    shared::measure(|line, cfg| {
        (
            ariki::guard::check_command(line, cfg).decision,
            "unmeasured",
        )
    });
}
