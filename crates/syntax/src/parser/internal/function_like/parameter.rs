use bumpalo::collections::Vec;

use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};
use crate::token::Token;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_function_like_parameter_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<FunctionLikeParameterList<'arena>, ParseError> {
        Ok(FunctionLikeParameterList {
            left_parenthesis: self.expect_span(state, T!["("])?,
            parameters: {
                let mut parameters = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    let token = state.cursor.peek()?;
                    if T![")"] == token.kind {
                        break;
                    }

                    let parameter = self.parse_function_like_parameter(state)?;
                    parameters.push(parameter);

                    match self.maybe_expect(state, T![","])? {
                        Some(comma) => {
                            commas.push(comma);
                        }
                        None => break,
                    }
                }

                TokenSeparatedSequence::new(parameters, commas)
            },
            right_parenthesis: self.expect_span(state, T![")"])?,
        })
    }

    pub(crate) fn parse_function_like_parameter(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<FunctionLikeParameter<'arena>, ParseError> {
        Ok(FunctionLikeParameter {
            attribute_lists: self.parse_attribute_list_sequence(state)?,
            modifiers: self.parse_modifier_sequence(state)?,
            hint: self.parse_type_hint(state)?,
            ellipsis: self.maybe_expect(state, T!["..."])?.map(|token| token.span),
            variable: self.parse_variable(state)?,
            default_value: self.parse_optional_function_like_parameter_default_value(state)?,
        })
    }

    pub(crate) fn parse_optional_function_like_parameter_default_value(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<FunctionLikeParameterDefaultValue<'arena>>, ParseError> {
        let token = state.cursor.lookahead(0)?;
        if let Some(Token { kind: T!["="], .. }) = token {
            Ok(Some(FunctionLikeParameterDefaultValue {
                equals: state.cursor.consume()?.span,
                value: self.parse_expression(state)?,
            }))
        } else {
            Ok(None)
        }
    }
}
