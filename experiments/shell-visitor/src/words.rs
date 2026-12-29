use super::arguments::{arguments, child, unknown_prefix};
use super::*;
pub(super) fn literal_name(name: &str) -> bool {
    name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
}
impl Visitor {
    fn program_name(&mut self, w: &Word) -> String {
        self.incomplete |= self.definitions.contains(&w.value)
            || matches!(w.value.as_str(), "sh" | "bash" | "env" | "zsh");
        if literal_name(&w.value) {
            return w.value.clone();
        }
        self.incomplete = true;
        "?".into()
    }
    fn emit(&mut self, w: &Word, ctx: Context) -> Visit {
        let loc = w.loc.as_ref().ok_or(Stop::Unsupported)?;
        let name = self.program_name(w);
        let start = ctx.base + loc.start.byte_offset;
        let end = ctx.base + loc.end.byte_offset;
        self.facts
            .push((name, start, end, ctx.role.into(), ctx.scope.into()));
        Ok(())
    }
    pub(super) fn simple(&mut self, c: &SimpleCommand, ctx: Context) -> Visit {
        let name = c.word_or_name.as_ref().ok_or(Stop::Unsupported)?;

        self.record_standalone(c, name);
        self.incomplete |= unknown_prefix(c);
        self.program(name, arguments(c)?, ctx)?;
        c.suffix
            .iter()
            .flat_map(|s| &s.0)
            .try_for_each(|item| self.expand(item, ctx.base, ctx.depth))
    }
    fn program(&mut self, name: &Word, args: Vec<&Word>, ctx: Context) -> Visit {
        if name.value == "ariki" {
            self.emit(name, ctx.role("wrapper"))?;
            self.emit(child(args)?, ctx.at("child", "job1"))?;
        } else {
            self.emit(name, ctx)?;
        }
        Ok(())
    }
}
