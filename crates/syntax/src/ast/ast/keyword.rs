use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Keyword<'arena> {
    pub span: Span,
    pub value: &'arena str,
}

impl HasSpan for Keyword<'_> {
    fn span(&self) -> Span {
        self.span
    }
}
