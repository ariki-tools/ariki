use super::*;
impl Visitor {
    fn branches(&mut self, condition: &CompoundList, body: &CompoundList, ctx: Context) -> Visit {
        self.list(condition, ctx.role("condition"))?;
        self.list(body, ctx.role("body"))
    }
    pub(super) fn compound(&mut self, c: &CompoundCommand, ctx: Context) -> Visit {
        self.descend(|v| v.visit_compound(c, ctx))
    }
    fn visit_compound(&mut self, c: &CompoundCommand, ctx: Context) -> Visit {
        use CompoundCommand::*;
        match c {
            Subshell(s) => self.list(&s.list, ctx.nested(&scope_name(ctx.depth + 1)?)),
            BraceGroup(b) => self.list(&b.list, ctx),
            IfClause(i) if i.elses.is_none() => self.branches(&i.condition, &i.then, ctx),
            WhileClause(w) => self.branches(&w.0, &w.1.list, ctx),
            CaseClause(c) => self.arms(c, ctx.role("case-arm")),
            _ => Err(Stop::Unsupported),
        }
    }
    fn arms(&mut self, c: &CaseClauseCommand, ctx: Context) -> Visit {
        let patterns = c.cases.iter().flat_map(|arm| &arm.patterns);
        self.incomplete |= std::iter::once(&c.value)
            .chain(patterns)
            .any(|w| w.value.contains("$(") || w.value.contains('`'));
        c.cases
            .iter()
            .filter_map(|arm| arm.cmd.as_ref())
            .try_for_each(|list| self.list(list, ctx))
    }
}
