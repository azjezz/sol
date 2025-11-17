use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;

pub mod do_while;
pub mod r#for;
pub mod foreach;
pub mod r#while;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Continue<'arena> {
    pub r#continue: Keyword<'arena>,
    pub level: Option<Expression<'arena>>,
    pub semicolon: Span,
}

/// Represents a break statement in PHP.
///
/// Example:
///
/// ```php
/// <?php
///
/// for ($i = 0; $i < 10; $i++) {
///   if ($i === 5) {
///     break;
///   }
/// }
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Break<'arena> {
    pub r#break: Keyword<'arena>,
    pub level: Option<Expression<'arena>>,
    pub semicolon: Span,
}

impl HasSpan for Continue<'_> {
    fn span(&self) -> Span {
        self.r#continue.span().encompass(&self.semicolon)
    }
}

impl HasSpan for Break<'_> {
    fn span(&self) -> Span {
        self.r#break.span().encompass(&self.semicolon)
    }
}
