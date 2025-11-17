use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Return<'arena> {
    pub r#return: Keyword<'arena>,
    pub value: Option<Expression<'arena>>,
    pub semicolon: Span,
}

impl HasSpan for Return<'_> {
    fn span(&self) -> Span {
        self.r#return.span().encompass(&self.semicolon)
    }
}
