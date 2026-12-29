use super::*;

fn starts_with_cd(p: &Pipeline) -> bool {
    let Some(Command::Simple(s)) = p.seq.first() else {
        return false;
    };
    s.word_or_name.as_ref().is_some_and(|w| w.value == "cd")
}

impl Visitor {
    pub(super) fn chain(&mut self, item: &CompoundListItem, ctx: Context) -> Visit {
        let CompoundListItem(chain, sep) = item;
        let first = &chain.first;
        let start = if starts_with_cd(first) {
            ctx.role("change-dir")
        } else {
            ctx
        };
        use SeparatorOperator::{Async, Sequence};
        match (sep, chain.additional.as_slice()) {
            (Async, []) => self.pipeline(first, ctx.at("background", "job1")),
            (Sequence, []) => self.pipeline(first, start),
            (Sequence, [AndOr::And(p) | AndOr::Or(p)]) => self.pair(first, p, ctx),
            _ => Err(Stop::Unsupported),
        }
    }
    fn pair(&mut self, first: &Pipeline, next: &Pipeline, ctx: Context) -> Visit {
        let (left, right) = if starts_with_cd(first) {
            ("change-dir", "command")
        } else {
            ("left", "right")
        };
        self.pipeline(first, ctx.role(left))?;
        self.pipeline(next, ctx.role(right))
    }
    fn pipeline(&mut self, p: &Pipeline, ctx: Context) -> Visit {
        match p.seq.as_slice() {
            [cmd] => self.command(cmd, ctx),
            [a, b] => {
                self.command(a, ctx.at("pipe-out", "pipe1"))?;
                self.command(b, ctx.at("pipe-in", "pipe2"))
            }
            _ => Err(Stop::Unsupported),
        }
    }
    fn command(&mut self, cmd: &Command, ctx: Context) -> Visit {
        self.charge()?;
        match cmd {
            Command::Simple(s) => self.simple(s, ctx),
            Command::Compound(c, redirects) => self.redirected(c, redirects, ctx),
            Command::Function(f) => self.define(f, ctx),
        }
    }
    fn redirected(
        &mut self,
        c: &CompoundCommand,
        redirects: &Option<RedirectList>,
        ctx: Context,
    ) -> Visit {
        self.incomplete |= unknown_redirect(redirects);
        self.compound(c, ctx)
    }
    fn define(&mut self, f: &FunctionDefinition, ctx: Context) -> Visit {
        self.definitions.push(f.fname.value.clone());
        self.incomplete |= f.body.1.is_some();
        let previous = self.deferred;
        self.deferred = true;
        let result = self.compound(&f.body.0, ctx.at("definition", "fn1"));
        self.deferred = previous;
        result
    }
}
fn unknown_redirect(redirects: &Option<RedirectList>) -> bool {
    redirects
        .iter()
        .flat_map(|list| &list.0)
        .any(|io| !literal_redirect(io))
}
