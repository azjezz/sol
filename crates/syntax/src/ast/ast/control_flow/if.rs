use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::statement::Statement;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct If<'arena> {
    pub r#if: Keyword<'arena>,
    pub left_parenthesis: Option<Span>,
    pub condition: &'arena Expression<'arena>,
    pub right_parenthesis: Option<Span>,
    pub body: IfBody<'arena>,
}

/// Represents the body of an `if` statement.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct IfBody<'arena> {
    pub statement: &'arena Statement<'arena>,
    pub else_clause: Option<IfElseClause<'arena>>,
}

/// Represents an `else` clause in an `if` statement.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct IfElseClause<'arena> {
    pub r#else: Keyword<'arena>,
    pub statement: &'arena Statement<'arena>,
}

impl<'arena> IfBody<'arena> {
    pub const fn has_else_clause(&self) -> bool {
        self.else_clause.is_some()
    }
}

impl HasSpan for If<'_> {
    fn span(&self) -> Span {
        self.r#if.span().encompass(&self.body.span())
    }
}

impl HasSpan for IfBody<'_> {
    fn span(&self) -> Span {
        if let Some(else_clause) = &self.else_clause {
            self.statement.span().encompass(&else_clause.span())
        } else {
            self.statement.span()
        }
    }
}

impl HasSpan for IfElseClause<'_> {
    fn span(&self) -> Span {
        self.r#else.span().encompass(&self.statement.span())
    }
}
