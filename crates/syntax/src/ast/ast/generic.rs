use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::type_hint::TypeHint;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TurbofishTypeArguments<'arena> {
    pub double_colon_less_than: Span, // ::<
    pub hints: TokenSeparatedSequence<'arena, TypeHint<'arena>>,
    pub right_angle: Span,
}

impl HasSpan for TurbofishTypeArguments<'_> {
    fn span(&self) -> Span {
        self.double_colon_less_than.encompass(&self.right_angle)
    }
}
