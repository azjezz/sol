use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::statement::Statement;
use crate::ast::sequence::Sequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Block<'arena> {
    pub left_brace: Span,
    pub statements: Sequence<'arena, Statement<'arena>>,
    pub right_brace: Span,
}

impl HasSpan for Block<'_> {
    fn span(&self) -> Span {
        self.left_brace.encompass(&self.right_brace)
    }
}
