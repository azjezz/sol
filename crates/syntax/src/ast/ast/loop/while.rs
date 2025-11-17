use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::statement::Statement;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct While<'arena> {
    pub r#while: Keyword<'arena>,
    pub left_parenthesis: Option<Span>,
    pub condition: &'arena Expression<'arena>,
    pub right_parenthesis: Option<Span>,
    pub body: WhileBody<'arena>,
}

/// Represents the body of a while statement.
pub type WhileBody<'arena> = &'arena Statement<'arena>;

impl HasSpan for While<'_> {
    fn span(&self) -> Span {
        self.r#while.span().encompass(&self.body.span())
    }
}
