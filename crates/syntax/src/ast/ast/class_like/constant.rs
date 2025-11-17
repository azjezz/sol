use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::attribute::AttributeList;
use crate::ast::ast::expression::Expression;
use crate::ast::ast::identifier::LocalIdentifier;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::modifier::Modifier;
use crate::ast::ast::type_hint::TypeHint;
use crate::ast::sequence::Sequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct ClassLikeConstant<'arena> {
    pub attribute_lists: Sequence<'arena, AttributeList<'arena>>,
    pub modifiers: Sequence<'arena, Modifier<'arena>>,
    pub r#const: Keyword<'arena>,
    pub hint: TypeHint<'arena>,
    pub name: LocalIdentifier<'arena>,
    pub equals: Span,
    pub value: Expression<'arena>,
    pub semicolon: Span,
}

impl HasSpan for ClassLikeConstant<'_> {
    fn span(&self) -> Span {
        if let Some(modifier) = self.modifiers.first() {
            modifier.span().encompass(&self.semicolon)
        } else {
            self.r#const.span().encompass(&self.semicolon)
        }
    }
}
