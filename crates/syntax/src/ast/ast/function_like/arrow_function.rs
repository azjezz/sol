use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::attribute::AttributeList;
use crate::ast::ast::expression::Expression;
use crate::ast::ast::function_like::parameter::FunctionLikeParameterList;
use crate::ast::ast::function_like::r#return::FunctionLikeReturnTypeHint;
use crate::ast::ast::keyword::Keyword;
use crate::ast::sequence::Sequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct ArrowFunction<'arena> {
    pub attribute_lists: Sequence<'arena, AttributeList<'arena>>,
    pub r#static: Option<Keyword<'arena>>,
    pub r#fn: Keyword<'arena>,
    pub parameter_list: FunctionLikeParameterList<'arena>,
    pub return_type_hint: FunctionLikeReturnTypeHint<'arena>,
    pub arrow: Span,
    pub expression: &'arena Expression<'arena>,
}

impl HasSpan for ArrowFunction<'_> {
    fn span(&self) -> Span {
        if let Some(attribute_list) = self.attribute_lists.first() {
            return attribute_list.span().encompass(&self.expression.span());
        }

        if let Some(r#static) = &self.r#static {
            return r#static.span().encompass(&self.expression.span());
        }

        self.r#fn.span().encompass(&self.expression.span())
    }
}
