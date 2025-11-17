use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Defer<'arena> {
    pub defer: Keyword<'arena>,
    pub expression: &'arena Expression<'arena>,
    pub semicolon: Span,
}

impl HasSpan for Defer<'_> {
    fn span(&self) -> Span {
        self.defer.span().encompass(&self.semicolon)
    }
}
