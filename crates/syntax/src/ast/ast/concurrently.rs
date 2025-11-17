use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Concurrently<'arena> {
    pub concurrently: Keyword<'arena>,
    pub left_brace: Span,
    pub expressions: TokenSeparatedSequence<'arena, Expression<'arena>>,
    pub right_brace: Span,
}

impl HasSpan for Concurrently<'_> {
    fn span(&self) -> Span {
        self.concurrently.span().encompass(&self.right_brace)
    }
}
