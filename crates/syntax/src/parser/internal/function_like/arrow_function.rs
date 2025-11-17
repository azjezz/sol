use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_arrow_function_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<ArrowFunction<'arena>, ParseError> {
        Ok(ArrowFunction {
            attribute_lists: attributes,
            r#static: self.maybe_expect_keyword(state, T!["static"])?,
            r#fn: self.expect_keyword(state, T!["fn"])?,
            parameter_list: self.parse_function_like_parameter_list(state)?,
            return_type_hint: self.parse_function_like_return_type_hint(state)?,
            arrow: self.expect_span(state, T!["=>"])?,
            expression: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
        })
    }
}
