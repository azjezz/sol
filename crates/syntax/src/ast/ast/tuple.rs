use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Tuple<'arena> {
    pub left_parenthesis: Span,
    pub elements: TokenSeparatedSequence<'arena, Expression<'arena>>,
    pub right_parenthesis: Span,
}

impl HasSpan for Tuple<'_> {
    fn span(&self) -> Span {
        self.left_parenthesis.encompass(&self.right_parenthesis)
    }
}
