use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Await<'arena> {
    pub r#await: Keyword<'arena>,
    pub expression: &'arena Expression<'arena>,
}

impl HasSpan for Await<'_> {
    fn span(&self) -> Span {
        self.r#await.span().encompass(&self.expression.span())
    }
}
