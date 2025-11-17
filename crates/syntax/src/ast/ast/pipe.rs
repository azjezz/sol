use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Pipe<'arena> {
    pub input: &'arena Expression<'arena>,
    /// The span of the pipe operator `|>`.
    pub operator: Span,
    /// The expression that must resolve to a callable.
    pub callable: &'arena Expression<'arena>,
}

impl HasSpan for Pipe<'_> {
    fn span(&self) -> Span {
        self.input.span().encompass(&self.callable.span())
    }
}
