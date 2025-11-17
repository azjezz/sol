use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_block(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Block<'arena>, ParseError> {
        Ok(Block {
            left_brace: self.expect_span(state, T!["{"])?,
            statements: {
                let mut statements = Vec::new_in(self.arena);
                loop {
                    let next = state.cursor.peek()?;
                    if matches!(next.kind, T!["}"]) {
                        break;
                    }

                    statements.push(self.parse_statement(state)?);
                }

                Sequence::new(statements)
            },
            right_brace: self.expect_span(state, T!["}"])?,
        })
    }
}
