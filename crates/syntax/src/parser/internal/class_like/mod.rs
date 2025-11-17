use bumpalo::collections::Vec;

use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

pub mod constant;
pub mod enum_case;
pub mod inheritance;
pub mod member;
pub mod method;
pub mod property;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_interface_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<Interface<'arena>, ParseError> {
        Ok(Interface {
            attribute_lists: attributes,
            interface: self.expect_keyword(state, T!["interface"])?,
            name: self.parse_local_identifier(state)?,
            type_parameters: self.parse_optional_type_parameter_list(state)?,
            extends: self.parse_optional_extends(state)?,
            left_brace: self.expect_span(state, T!["{"])?,
            members: {
                let mut members = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.lookahead(0)?.map(|t| t.kind), Some(T!["}"])) {
                        break;
                    }

                    members.push(self.parse_classlike_member(state)?);
                }

                Sequence::new(members)
            },
            right_brace: self.expect_span(state, T!["}"])?,
        })
    }

    pub(crate) fn parse_class_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<Class<'arena>, ParseError> {
        let modifiers = self.parse_modifier_sequence(state)?;

        self.parse_class_with_attributes_and_modifiers(state, attributes, modifiers)
    }

    pub(crate) fn parse_class_with_attributes_and_modifiers(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
        modifiers: Sequence<'arena, Modifier<'arena>>,
    ) -> Result<Class<'arena>, ParseError> {
        Ok(Class {
            attribute_lists: attributes,
            modifiers,
            class: self.expect_keyword(state, T!["class"])?,
            name: self.parse_local_identifier(state)?,
            type_parameters: self.parse_optional_type_parameter_list(state)?,
            extends: self.parse_optional_extends(state)?,
            implements: self.parse_optional_implements(state)?,
            left_brace: self.expect_span(state, T!["{"])?,
            members: {
                let mut members = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.lookahead(0)?.map(|t| t.kind), Some(T!["}"])) {
                        break;
                    }

                    members.push(self.parse_classlike_member(state)?);
                }

                Sequence::new(members)
            },
            right_brace: self.expect_span(state, T!["}"])?,
        })
    }

    pub(crate) fn parse_enum_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<Enum<'arena>, ParseError> {
        Ok(Enum {
            attribute_lists: attributes,
            r#enum: self.expect_keyword(state, T!["enum"])?,
            name: self.parse_local_identifier(state)?,
            type_parameters: self.parse_optional_type_parameter_list(state)?,
            backing_type_hint: self.parse_optional_enum_backing_type_hint(state)?,
            implements: self.parse_optional_implements(state)?,
            left_brace: self.expect_span(state, T!["{"])?,
            members: {
                let mut members = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.lookahead(0)?.map(|t| t.kind), Some(T!["}"])) {
                        break;
                    }

                    members.push(self.parse_classlike_member(state)?);
                }
                Sequence::new(members)
            },
            right_brace: self.expect_span(state, T!["}"])?,
        })
    }

    pub(crate) fn parse_optional_enum_backing_type_hint(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<EnumBackingTypeHint<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T![":"]) => Some(EnumBackingTypeHint {
                colon: state.cursor.consume()?.span,
                hint: self.parse_type_hint(state)?,
            }),
            _ => None,
        })
    }
}
