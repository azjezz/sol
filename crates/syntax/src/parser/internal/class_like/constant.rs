use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_class_like_constant_with_attributes_and_modifiers(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attribute_lists: Sequence<'arena, AttributeList<'arena>>,
        modifiers: Sequence<'arena, Modifier<'arena>>,
    ) -> Result<ClassLikeConstant<'arena>, ParseError> {
        Ok(ClassLikeConstant {
            attribute_lists,
            modifiers,
            r#const: self.expect_keyword(state, T!["const"])?,
            hint: self.parse_type_hint(state)?,
            name: self.parse_local_identifier(state)?,
            equals: self.expect_span(state, T!["="])?,
            value: self.parse_expression(state)?,
            semicolon: self.expect_span(state, T![";"])?,
        })
    }
}
