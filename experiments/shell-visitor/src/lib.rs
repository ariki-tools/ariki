//! Offline comparison only. Never use this crate to authorize commands.
use brush_parser::{
    Parser, ParserOptions,
    ast::*,
    word::{self, WordPiece, WordPieceWithSource},
};
use std::io::Cursor;

#[derive(Debug, PartialEq)]
enum Stop {
    Syntax,
    Limit,
    Unsupported,
}

type Visit = Result<(), Stop>;
type Fact = (String, usize, usize, String, String);
mod arguments;
mod commands;
mod comparison;
mod compound;
mod expansions;
#[cfg(test)]
mod fixtures;
mod invocation;
#[cfg(test)]
mod limits;
mod literals;
mod words;
pub use comparison::shadow;

#[derive(Clone, Copy)]
struct Context<'a> {
    base: usize,
    role: &'a str,
    scope: &'a str,
    depth: usize,
}
impl<'a> Context<'a> {
    fn role(self, role: &'a str) -> Self {
        Self { role, ..self }
    }
    fn at(self, role: &'a str, scope: &'a str) -> Self {
        Self {
            role,
            scope,
            ..self
        }
    }
    fn nested(self, scope: &'a str) -> Self {
        Self {
            scope,
            depth: self.depth + 1,
            ..self
        }
    }
}

#[derive(Default)]
struct Visitor {
    facts: Vec<Fact>,
    definitions: Vec<String>,
    standalone: Vec<String>,
    deferred: bool,
    incomplete: bool,
    nesting: usize,
    nodes: usize,
}

use literals::literal_redirect;

fn scope_name(depth: usize) -> Result<String, Stop> {
    match depth {
        0 => Ok("root".into()),
        1..=8 => Ok(format!("sub{depth}")),
        _ => Err(Stop::Limit),
    }
}
impl Visitor {
    fn charge(&mut self) -> Visit {
        if self.nodes >= 256 {
            return Err(Stop::Limit);
        }
        self.nodes += 1;
        Ok(())
    }
    fn descend(&mut self, visit: impl FnOnce(&mut Self) -> Visit) -> Visit {
        if self.nesting >= 8 {
            return Err(Stop::Limit);
        }
        self.nesting += 1;
        let result = visit(self);
        self.nesting -= 1;
        result
    }
    fn parse(&mut self, source: &str, base: usize, role: &str, depth: usize) -> Visit {
        if source.len() > 4096 {
            return Err(Stop::Limit);
        }
        let scope = scope_name(depth)?;
        let program = Parser::new(Cursor::new(source.as_bytes()), &ParserOptions::default())
            .parse_program()
            .map_err(|_| Stop::Syntax)?;
        let ctx = Context {
            base,
            role,
            scope: &scope,
            depth,
        };
        program
            .complete_commands
            .iter()
            .try_for_each(|list| self.list(list, ctx))
    }
    fn list(&mut self, list: &CompoundList, ctx: Context) -> Visit {
        if ctx.depth > 8 {
            return Err(Stop::Limit);
        }
        list.0.iter().try_for_each(|item| self.chain(item, ctx))
    }
    #[cfg(test)]
    fn outcome(&self, result: &Visit) -> &'static str {
        match self.verdict() {
            "allow" if result.is_err() => "unknown",
            other => other,
        }
    }
    #[cfg(test)]
    fn active(&self, name: &str) -> bool {
        self.facts
            .iter()
            .any(|f| f.3 != "definition" && f.0 == name)
    }
    #[cfg(test)]
    fn verdict(&self) -> &'static str {
        if self.active("inspect") {
            return "deny";
        }
        if self.active("build") {
            return "ask";
        }
        if self.incomplete {
            return "unknown";
        }
        "allow"
    }
}
