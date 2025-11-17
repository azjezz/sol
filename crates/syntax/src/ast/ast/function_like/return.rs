use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::type_hint::TypeHint;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct FunctionLikeReturnTypeHint<'arena> {
    pub colon: Span,
    pub hint: TypeHint<'arena>,
}

impl HasSpan for FunctionLikeReturnTypeHint<'_> {
    fn span(&self) -> Span {
        self.colon.encompass(&self.hint.span())
    }
}
