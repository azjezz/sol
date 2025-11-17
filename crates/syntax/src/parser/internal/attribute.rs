use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};
use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_attribute_list_sequence(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Sequence<'arena, AttributeList<'arena>>, ParseError> {
        let mut inner = Vec::new_in(self.arena);
        loop {
            let next = state.cursor.peek()?;
            if next.kind == T!["#["] {
                inner.push(self.parse_attribute_list(state)?);
            } else {
                break;
            }
        }

        Ok(Sequence::new(inner))
    }

    pub(crate) fn parse_attribute_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<AttributeList<'arena>, ParseError> {
        Ok(AttributeList {
            hash_left_bracket: self.expect_span(state, T!["#["])?,
            attributes: {
                let mut attributes = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    let next = state.cursor.peek()?;
                    if next.kind == T!["]"] {
                        break;
                    }

                    attributes.push(self.parse_attribute(state)?);

                    let next = state.cursor.peek()?;
                    if next.kind == T![","] {
                        commas.push(state.cursor.consume()?);
                    } else {
                        break;
                    }
                }

                TokenSeparatedSequence::new(attributes, commas)
            },
            right_bracket: self.expect_span(state, T!["]"])?,
        })
    }

    pub(crate) fn parse_attribute(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Attribute<'arena>, ParseError> {
        Ok(Attribute {
            name: self.parse_identifier(state)?,
            argument_list: self.parse_optional_argument_list(state)?,
        })
    }
}
