use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::identifier::LocalIdentifier;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::type_hint::hint::TypeHint;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct WhereClause<'arena> {
    pub r#where: Keyword<'arena>,
    pub constraints: TokenSeparatedSequence<'arena, WhereConstraint<'arena>>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct WhereConstraint<'arena> {
    pub parameter: LocalIdentifier<'arena>,
    pub r#is: Keyword<'arena>,
    pub hint: TypeHint<'arena>,
}

impl HasSpan for WhereClause<'_> {
    fn span(&self) -> Span {
        if let Some(last) = self.constraints.nodes.last() {
            self.r#where.span().encompass(&last.span())
        } else {
            self.r#where.span()
        }
    }
}

impl HasSpan for WhereConstraint<'_> {
    fn span(&self) -> Span {
        self.parameter.span().encompass(&self.hint.span())
    }
}
