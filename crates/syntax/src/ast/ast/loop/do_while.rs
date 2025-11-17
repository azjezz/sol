use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::statement::Statement;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct DoWhile<'arena> {
    pub r#do: Keyword<'arena>,
    pub statement: &'arena Statement<'arena>,
    pub r#while: Keyword<'arena>,
    pub left_parenthesis: Option<Span>,
    pub condition: &'arena Expression<'arena>,
    pub right_parenthesis: Option<Span>,
    pub semicolon: Span,
}

impl HasSpan for DoWhile<'_> {
    fn span(&self) -> Span {
        self.r#do.span().encompass(&self.semicolon)
    }
}
