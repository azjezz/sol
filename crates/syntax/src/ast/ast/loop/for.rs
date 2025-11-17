use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::statement::Statement;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct For<'arena> {
    pub r#for: Keyword<'arena>,
    pub left_parenthesis: Option<Span>,
    pub initializations: TokenSeparatedSequence<'arena, Expression<'arena>>,
    pub initializations_semicolon: Span,
    pub conditions: TokenSeparatedSequence<'arena, Expression<'arena>>,
    pub conditions_semicolon: Span,
    pub increments: TokenSeparatedSequence<'arena, Expression<'arena>>,
    pub right_parenthesis: Option<Span>,
    pub body: ForBody<'arena>,
}

/// Represents the body of a for statement.
pub type ForBody<'arena> = &'arena Statement<'arena>;

impl HasSpan for For<'_> {
    fn span(&self) -> Span {
        self.r#for.span().encompass(&self.body.span())
    }
}
