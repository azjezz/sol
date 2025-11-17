use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Variable<'arena> {
    pub span: Span,
    pub name: &'arena str,
}

impl HasSpan for Variable<'_> {
    fn span(&self) -> Span {
        self.span
    }
}
