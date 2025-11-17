use serde::Serialize;
use strum::Display;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::token::GetPrecedence;
use crate::token::Precedence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum UnaryPrefixOperator {
    BitwiseNot(Span),   // `~$expr`
    Not(Span),          // `!$expr`
    PreIncrement(Span), // `++$expr`
    PreDecrement(Span), // `--$expr`
    Plus(Span),         // `+$expr`
    Negation(Span),     // `-$expr`
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum UnaryPostfixOperator {
    PostIncrement(Span), // `$expr++`
    PostDecrement(Span), // `$expr--`
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct UnaryPrefix<'arena> {
    pub operator: UnaryPrefixOperator,
    pub operand: &'arena Expression<'arena>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct UnaryPostfix<'arena> {
    pub operand: &'arena Expression<'arena>,
    pub operator: UnaryPostfixOperator,
}

impl UnaryPrefixOperator {
    #[inline]
    pub const fn is_constant(&self) -> bool {
        matches!(
            self,
            Self::BitwiseNot(_)
                | Self::Not(_)
                | Self::PreIncrement(_)
                | Self::PreDecrement(_)
                | Self::Plus(_)
                | Self::Negation(_)
        )
    }
    #[inline]
    pub const fn is_arithmetic(&self) -> bool {
        matches!(
            self,
            Self::Plus(_) | Self::Negation(_) | Self::PreIncrement(_) | Self::PreDecrement(_)
        )
    }

    #[inline]
    pub const fn is_increment_or_decrement(&self) -> bool {
        matches!(self, Self::PreIncrement(_) | Self::PreDecrement(_))
    }

    #[inline]
    pub const fn is_not(&self) -> bool {
        matches!(self, Self::Not(_))
    }

    #[inline]
    pub fn as_str(&self) -> &'static str {
        match self {
            UnaryPrefixOperator::BitwiseNot(_) => "~",
            UnaryPrefixOperator::Not(_) => "!",
            UnaryPrefixOperator::PreIncrement(_) => "++",
            UnaryPrefixOperator::PreDecrement(_) => "--",
            UnaryPrefixOperator::Plus(_) => "+",
            UnaryPrefixOperator::Negation(_) => "-",
        }
    }

    #[inline]
    pub const fn is_same_as(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::BitwiseNot(_), Self::BitwiseNot(_))
                | (Self::Not(_), Self::Not(_))
                | (Self::PreIncrement(_), Self::PreIncrement(_))
                | (Self::PreDecrement(_), Self::PreDecrement(_))
                | (Self::Plus(_), Self::Plus(_))
                | (Self::Negation(_), Self::Negation(_))
        )
    }
}

impl GetPrecedence for UnaryPrefixOperator {
    fn precedence(&self) -> Precedence {
        match self {
            Self::PreIncrement(_) | Self::PreDecrement(_) => Precedence::IncDec,
            _ => Precedence::Unary,
        }
    }
}

impl UnaryPostfixOperator {
    #[inline]
    pub const fn is_constant(&self) -> bool {
        match self {
            Self::PostIncrement(_) | Self::PostDecrement(_) => false,
        }
    }

    #[inline]
    pub const fn as_str<'a>(&self) -> &'a str {
        match self {
            UnaryPostfixOperator::PostIncrement(_) => "++",
            UnaryPostfixOperator::PostDecrement(_) => "--",
        }
    }

    #[inline]
    pub const fn is_same_as(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::PostIncrement(_), Self::PostIncrement(_))
                | (Self::PostDecrement(_), Self::PostDecrement(_))
        )
    }
}

impl GetPrecedence for UnaryPostfixOperator {
    fn precedence(&self) -> Precedence {
        match self {
            Self::PostIncrement(_) | Self::PostDecrement(_) => Precedence::Unary,
        }
    }
}

impl HasSpan for UnaryPrefixOperator {
    fn span(&self) -> Span {
        match self {
            Self::BitwiseNot(span) => *span,
            Self::Not(span) => *span,
            Self::PreIncrement(span) => *span,
            Self::PreDecrement(span) => *span,
            Self::Plus(span) => *span,
            Self::Negation(span) => *span,
        }
    }
}

impl HasSpan for UnaryPostfixOperator {
    fn span(&self) -> Span {
        match self {
            Self::PostIncrement(span) => *span,
            Self::PostDecrement(span) => *span,
        }
    }
}

impl HasSpan for UnaryPrefix<'_> {
    fn span(&self) -> Span {
        self.operator.span().encompass(&self.operand.span())
    }
}

impl HasSpan for UnaryPostfix<'_> {
    fn span(&self) -> Span {
        self.operand.span().encompass(&self.operator.span())
    }
}
