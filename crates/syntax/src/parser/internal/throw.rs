use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_throw(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Throw<'arena>, ParseError> {
        Ok(Throw {
            throw: self.expect_keyword(state, T!["throw"])?,
            exception: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
        })
    }
}
