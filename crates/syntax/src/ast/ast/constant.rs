use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::attribute::AttributeList;
use crate::ast::ast::expression::Expression;
use crate::ast::ast::identifier::LocalIdentifier;
use crate::ast::ast::keyword::Keyword;
use crate::ast::sequence::Sequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Constant<'arena> {
    pub attribute_lists: Sequence<'arena, AttributeList<'arena>>,
    pub r#const: Keyword<'arena>,
    pub name: LocalIdentifier<'arena>,
    pub equals: Span,
    pub value: Expression<'arena>,
    pub semicolon: Span,
}

impl HasSpan for Constant<'_> {
    fn span(&self) -> Span {
        self.r#const.span().encompass(&self.semicolon)
    }
}
