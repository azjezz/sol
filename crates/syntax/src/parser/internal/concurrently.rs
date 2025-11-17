use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_concurrently(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Concurrently<'arena>, ParseError> {
        Ok(Concurrently {
            concurrently: self.expect_keyword(state, T!["concurrently"])?,
            left_brace: self.expect_span(state, T!["{"])?,
            expressions: {
                let mut expressions = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.peek()?.kind, T!["}"]) {
                        break;
                    }

                    expressions.push(self.parse_expression(state)?);

                    match state.cursor.peek()?.kind {
                        T![","] => {
                            commas.push(state.cursor.consume()?);
                        }
                        _ => {
                            break;
                        }
                    }
                }

                TokenSeparatedSequence::new(expressions, commas)
            },
            right_brace: self.expect_span(state, T!["}"])?,
        })
    }
}
