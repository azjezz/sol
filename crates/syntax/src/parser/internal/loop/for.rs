use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_for(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<For<'arena>, ParseError> {
        Ok(For {
            r#for: self.expect_keyword(state, T!["for"])?,
            left_parenthesis: self.maybe_expect(state, T!["("])?.map(|t| t.span),
            initializations: {
                let mut initializations = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.peek()?.kind, T![";"]) {
                        break;
                    }

                    initializations.push(self.parse_expression(state)?);

                    match state.cursor.peek()?.kind {
                        T![","] => {
                            commas.push(state.cursor.consume()?);
                        }
                        _ => {
                            break;
                        }
                    }
                }

                TokenSeparatedSequence::new(initializations, commas)
            },
            initializations_semicolon: self.expect_span(state, T![";"])?,
            conditions: {
                let mut conditions = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.peek()?.kind, T![";"]) {
                        break;
                    }

                    conditions.push(self.parse_expression(state)?);

                    match state.cursor.peek()?.kind {
                        T![","] => {
                            commas.push(state.cursor.consume()?);
                        }
                        _ => {
                            break;
                        }
                    }
                }

                TokenSeparatedSequence::new(conditions, commas)
            },
            conditions_semicolon: self.expect_span(state, T![";"])?,
            increments: {
                let mut increments = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.peek()?.kind, T![")"]) {
                        break;
                    }

                    increments.push(self.parse_expression(state)?);

                    match state.cursor.peek()?.kind {
                        T![","] => {
                            commas.push(state.cursor.consume()?);
                        }
                        _ => {
                            break;
                        }
                    }
                }

                TokenSeparatedSequence::new(increments, commas)
            },
            right_parenthesis: self.maybe_expect(state, T![")"])?.map(|t| t.span),
            body: {
                let stmt = self.parse_statement(state)?;

                self.arena.alloc(stmt)
            },
        })
    }
}
