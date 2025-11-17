use serde::Serialize;
use strum::Display;

use sol_source::HasSourceId;
use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Match<'arena> {
    pub r#match: Keyword<'arena>,
    pub left_parenthesis: Option<Span>,
    pub expression: &'arena Expression<'arena>,
    pub right_parenthesis: Option<Span>,
    pub left_brace: Span,
    pub arms: TokenSeparatedSequence<'arena, MatchArm<'arena>>,
    pub right_brace: Span,
}

/// Represents a single arm within a match expression.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum MatchArm<'arena> {
    Expression(MatchExpressionArm<'arena>),
    Default(MatchDefaultArm<'arena>),
}

/// Represents a single arm within a match statement.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct MatchExpressionArm<'arena> {
    pub conditions: TokenSeparatedSequence<'arena, Expression<'arena>>,
    pub arrow: Span,
    pub expression: &'arena Expression<'arena>,
}

/// Represents the default arm within a match statement.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct MatchDefaultArm<'arena> {
    pub default: Keyword<'arena>,
    pub arrow: Span,
    pub expression: &'arena Expression<'arena>,
}

impl<'arena> MatchArm<'arena> {
    #[inline]
    pub const fn is_default(&self) -> bool {
        matches!(self, MatchArm::Default(_))
    }

    #[inline]
    pub const fn is_conditional(&self) -> bool {
        matches!(self, MatchArm::Expression(_))
    }

    #[inline]
    pub fn expression(&self) -> &Expression<'arena> {
        match self {
            MatchArm::Expression(arm) => arm.expression,
            MatchArm::Default(arm) => arm.expression,
        }
    }
}

impl HasSpan for Match<'_> {
    fn span(&self) -> Span {
        self.r#match.span().encompass(&self.right_brace)
    }
}

impl HasSpan for MatchArm<'_> {
    fn span(&self) -> Span {
        match &self {
            MatchArm::Expression(e) => e.span(),
            MatchArm::Default(d) => d.span(),
        }
    }
}

impl HasSpan for MatchExpressionArm<'_> {
    fn span(&self) -> Span {
        self.conditions
            .span(self.arrow.source_id(), self.arrow.start())
            .encompass(&self.expression.span())
    }
}

impl HasSpan for MatchDefaultArm<'_> {
    fn span(&self) -> Span {
        self.default.span().encompass(&self.expression.span())
    }
}
