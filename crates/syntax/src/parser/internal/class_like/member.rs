use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_classlike_member(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<ClassLikeMember<'arena>, ParseError> {
        Ok(match state.cursor.peek()?.kind {
            T!["#["] => {
                let attributes = self.parse_attribute_list_sequence(state)?;

                self.parse_classlike_member_with_attributes(state, attributes)?
            }
            k if k.is_modifier() => {
                let modifiers = self.parse_modifier_sequence(state)?;

                self.parse_classlike_member_with_attributes_and_modifiers(
                    state,
                    Sequence::empty(self.arena),
                    modifiers,
                )?
            }
            T!["const"] => ClassLikeMember::Constant(
                self.parse_class_like_constant_with_attributes_and_modifiers(
                    state,
                    Sequence::empty(self.arena),
                    Sequence::empty(self.arena),
                )?,
            ),
            T!["function"] => {
                ClassLikeMember::Method(self.parse_method_with_attributes_and_modifiers(
                    state,
                    Sequence::empty(self.arena),
                    Sequence::empty(self.arena),
                )?)
            }
            T!["case"] => ClassLikeMember::EnumCase(
                self.parse_enum_case_with_attributes(state, Sequence::empty(self.arena))?,
            ),
            _ => ClassLikeMember::Property(self.parse_property_with_attributes_and_modifiers(
                state,
                Sequence::empty(self.arena),
                Sequence::empty(self.arena),
            )?),
        })
    }

    pub(crate) fn parse_classlike_member_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<ClassLikeMember<'arena>, ParseError> {
        Ok(match state.cursor.peek()?.kind {
            k if k.is_modifier() => {
                let modifiers = self.parse_modifier_sequence(state)?;

                self.parse_classlike_member_with_attributes_and_modifiers(
                    state, attributes, modifiers,
                )?
            }
            T!["case"] => {
                ClassLikeMember::EnumCase(self.parse_enum_case_with_attributes(state, attributes)?)
            }
            T!["const"] => ClassLikeMember::Constant(
                self.parse_class_like_constant_with_attributes_and_modifiers(
                    state,
                    attributes,
                    Sequence::empty(self.arena),
                )?,
            ),
            T!["function"] => {
                ClassLikeMember::Method(self.parse_method_with_attributes_and_modifiers(
                    state,
                    attributes,
                    Sequence::empty(self.arena),
                )?)
            }
            _ => ClassLikeMember::Property(self.parse_property_with_attributes_and_modifiers(
                state,
                attributes,
                Sequence::empty(self.arena),
            )?),
        })
    }

    pub(crate) fn parse_classlike_member_with_attributes_and_modifiers(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
        modifiers: Sequence<'arena, Modifier<'arena>>,
    ) -> Result<ClassLikeMember<'arena>, ParseError> {
        Ok(match state.cursor.peek()?.kind {
            T!["const"] => ClassLikeMember::Constant(
                self.parse_class_like_constant_with_attributes_and_modifiers(
                    state, attributes, modifiers,
                )?,
            ),
            T!["function"] => ClassLikeMember::Method(
                self.parse_method_with_attributes_and_modifiers(state, attributes, modifiers)?,
            ),
            _ => ClassLikeMember::Property(
                self.parse_property_with_attributes_and_modifiers(state, attributes, modifiers)?,
            ),
        })
    }
}
