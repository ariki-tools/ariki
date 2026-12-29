use super::*;
use CommandPrefixOrSuffixItem as Item;
use WordPiece::*;
fn expandable(item: &Item) -> Result<Option<(&Word, bool)>, Stop> {
    match item {
        Item::Word(w) | Item::AssignmentWord(_, w) => Ok(Some((w, false))),
        Item::IoRedirect(IoRedirect::HereDocument(_, h)) if h.requires_expansion => heredoc(h),
        _ => Ok(None),
    }
}
fn heredoc(h: &IoHereDocument) -> Result<Option<(&Word, bool)>, Stop> {
    if h.remove_tabs {
        return Err(Stop::Unsupported);
    }
    Ok(Some((&h.doc, true)))
}

impl Visitor {
    pub(super) fn expand(&mut self, item: &Item, base: usize, depth: usize) -> Visit {
        self.charge()?;
        self.incomplete |= literals::unresolved_target(item);
        let Some((w, is_doc)) = expandable(item)? else {
            return Ok(());
        };
        let opts = ParserOptions::default();
        let parse = if is_doc {
            word::parse_heredoc
        } else {
            word::parse
        };
        let pieces = parse(&w.value, &opts);
        let offset = position(w)?;
        let parts = pieces.map_err(|_| Stop::Syntax)?;
        self.pieces(&parts, base + offset, depth)
    }
    fn pieces(&mut self, pieces: &[WordPieceWithSource], base: usize, depth: usize) -> Visit {
        pieces
            .iter()
            .try_for_each(|p| self.visit_piece(p, base, depth))
    }
    fn substitution(&mut self, body: &str, start: usize, depth: usize) -> Visit {
        self.descend(|v| v.parse(body, start + 2, "substitution", depth + 1))
    }
    fn visit_piece(&mut self, p: &WordPieceWithSource, base: usize, depth: usize) -> Visit {
        self.charge()?;
        let start = base + p.start_index;
        match &p.piece {
            DoubleQuotedSequence(inner) => self.pieces(inner, base, depth)?,
            CommandSubstitution(body) => self.substitution(body, start, depth)?,
            Text(_) | SingleQuotedText(_) | EscapeSequence(_) => {}
            _ => self.incomplete = true,
        }
        Ok(())
    }
}

fn position(w: &Word) -> Result<usize, Stop> {
    let span = w.loc.as_ref().ok_or(Stop::Unsupported)?;
    Ok(span.start.byte_offset)
}
