use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::attribute::AttributeList;
use crate::ast::ast::block::Block;
use crate::ast::ast::function_like::parameter::FunctionLikeParameterList;
use crate::ast::ast::function_like::r#return::FunctionLikeReturnTypeHint;
use crate::ast::ast::identifier::LocalIdentifier;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::type_hint::TypeParameterList;
use crate::ast::sequence::Sequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Function<'arena> {
    pub attribute_lists: Sequence<'arena, AttributeList<'arena>>,
    pub function: Keyword<'arena>,
    pub name: LocalIdentifier<'arena>,
    pub type_parameters: Option<TypeParameterList<'arena>>,
    pub parameter_list: FunctionLikeParameterList<'arena>,
    pub return_type_hint: FunctionLikeReturnTypeHint<'arena>,
    pub body: Block<'arena>,
}

impl HasSpan for Function<'_> {
    fn span(&self) -> Span {
        if let Some(attribute_list) = self.attribute_lists.first() {
            return attribute_list.span().encompass(&self.body.span());
        }

        self.function.span().encompass(&self.body.span())
    }
}
