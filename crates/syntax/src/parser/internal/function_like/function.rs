use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_function_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<Function<'arena>, ParseError> {
        Ok(Function {
            attribute_lists: attributes,
            function: self.expect_keyword(state, T!["function"])?,
            name: self.parse_local_identifier(state)?,
            type_parameters: self.parse_optional_type_parameter_list(state)?,
            parameter_list: self.parse_function_like_parameter_list(state)?,
            return_type_hint: self.parse_function_like_return_type_hint(state)?,
            body: self.parse_block(state)?,
        })
    }
}
