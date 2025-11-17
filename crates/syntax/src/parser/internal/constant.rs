use crate::T;
use crate::ast::Sequence;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_constant_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attribute_lists: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<Constant<'arena>, ParseError> {
        Ok(Constant {
            attribute_lists,
            r#const: self.expect_keyword(state, T!["const"])?,
            name: self.parse_local_identifier(state)?,
            equals: self.expect_span(state, T!["="])?,
            value: self.parse_expression(state)?,
            semicolon: self.expect_span(state, T![";"])?,
        })
    }
}
