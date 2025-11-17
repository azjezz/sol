use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_vec_array(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<VecArray<'arena>, ParseError> {
        Ok(VecArray {
            vec: self.expect_keyword(state, T!["vec"])?,
            left_bracket: self.expect_span(state, T!["["])?,
            elements: {
                let mut elements = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    let next = state.cursor.peek()?;
                    if next.kind == T!["]"] {
                        break;
                    }

                    elements.push(self.parse_vec_element(state)?);

                    let next = state.cursor.peek()?;
                    if next.kind == T![","] {
                        commas.push(state.cursor.consume()?);
                    } else {
                        break;
                    }
                }

                TokenSeparatedSequence::new(elements, commas)
            },
            right_bracket: self.expect_span(state, T!["]"])?,
        })
    }

    /// Parses a Sol dict array: `dict[1 => 'one', 2 => 'two']`
    pub(crate) fn parse_dict_array(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<DictArray<'arena>, ParseError> {
        Ok(DictArray {
            dict: self.expect_keyword(state, T!["dict"])?,
            left_bracket: self.expect_span(state, T!["["])?,
            elements: {
                let mut elements = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    let next = state.cursor.peek()?;
                    if next.kind == T!["]"] {
                        break;
                    }

                    elements.push(self.parse_dict_element(state)?);

                    let next = state.cursor.peek()?;
                    if next.kind == T![","] {
                        commas.push(state.cursor.consume()?);
                    } else {
                        break;
                    }
                }

                TokenSeparatedSequence::new(elements, commas)
            },
            right_bracket: self.expect_span(state, T!["]"])?,
        })
    }

    /// Parses a vec array element (value or variadic)
    pub(crate) fn parse_vec_element(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<VecElement<'arena>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["..."]) => {
                let ellipsis = state.cursor.consume()?.span;
                let value = {
                    let expression = self.parse_expression(state)?;
                    self.arena.alloc(expression)
                };

                VecElement::Variadic(VariadicArrayElement { ellipsis, value })
            }
            _ => {
                let expression = {
                    let expression = self.parse_expression(state)?;
                    self.arena.alloc(expression)
                };

                VecElement::Value(ValueArrayElement { value: expression })
            }
        })
    }

    /// Parses a dict array element (key-value or variadic)
    pub(crate) fn parse_dict_element(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<DictElement<'arena>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["..."]) => {
                let ellipsis = state.cursor.consume()?.span;
                let value = {
                    let expression = self.parse_expression(state)?;
                    self.arena.alloc(expression)
                };

                DictElement::Variadic(VariadicArrayElement { ellipsis, value })
            }
            _ => {
                let key = {
                    let expression = self.parse_expression(state)?;
                    self.arena.alloc(expression)
                };

                let double_arrow = self.expect_span(state, T!["=>"])?;

                let value = {
                    let expression = self.parse_expression(state)?;
                    self.arena.alloc(expression)
                };

                DictElement::KeyValue(KeyValueArrayElement {
                    key,
                    double_arrow,
                    value,
                })
            }
        })
    }
}
