use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};
use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_optional_argument_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<ArgumentList<'arena>>, ParseError> {
        if state.cursor.peek()?.kind == T!["("] {
            Ok(Some(self.parse_argument_list(state)?))
        } else {
            Ok(None)
        }
    }

    pub(crate) fn parse_argument_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<ArgumentList<'arena>, ParseError> {
        Ok(ArgumentList {
            left_parenthesis: self.expect_span(state, T!["("])?,
            arguments: {
                let mut arguments = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    let next = state.cursor.peek()?;
                    if next.kind == T![")"] {
                        break;
                    }

                    arguments.push(self.parse_argument(state)?);

                    let next = state.cursor.peek()?;
                    if next.kind == T![","] {
                        commas.push(state.cursor.consume()?);
                    } else {
                        break;
                    }
                }

                TokenSeparatedSequence::new(arguments, commas)
            },
            right_parenthesis: self.expect_span(state, T![")"])?,
        })
    }

    pub(crate) fn parse_argument(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Argument<'arena>, ParseError> {
        if state.cursor.peek()?.kind.is_identifier_maybe_reserved()
            && matches!(
                state.cursor.lookahead(1)?.map(|token| token.kind),
                Some(T![":"])
            )
        {
            return Ok(Argument::Named(NamedArgument {
                name: self.parse_local_identifier(state)?,
                colon: state.cursor.consume()?.span,
                value: self.parse_expression(state)?,
            }));
        }

        Ok(Argument::Positional(PositionalArgument {
            ellipsis: self.maybe_expect(state, T!["..."])?.map(|token| token.span),
            value: self.parse_expression(state)?,
        }))
    }
}
