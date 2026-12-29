use super::arguments::{arguments, child};
use super::*;
enum Invocation<'a> {
    Direct,
    Unknown,
    Run(&'a Word),
}

fn invocation<'a>(c: &'a SimpleCommand, name: &Word) -> Invocation<'a> {
    let Ok(args) = arguments(c) else {
        return Invocation::Unknown;
    };
    if name.value != "ariki" {
        return Invocation::Direct;
    }
    match args.first().map(|word| word.value.as_str()) {
        Some("run") => child(args).map_or(Invocation::Unknown, Invocation::Run),
        Some("check" | "doctor") | None => Invocation::Direct,
        _ => Invocation::Unknown,
    }
}

impl Visitor {
    pub(super) fn record_invocation(
        &mut self,
        c: &SimpleCommand,
        name: &Word,
        ctx: Context,
    ) -> Visit {
        let action = invocation(c, name);
        self.incomplete |= matches!(action, Invocation::Unknown);
        let Invocation::Run(cmd) = action else {
            return self.emit(name, ctx);
        };
        self.emit(name, ctx.role("wrapper"))?;
        self.incomplete |= cmd.value == "ariki";
        self.emit(cmd, ctx.at("child", "job1"))
    }
}
