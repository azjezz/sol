use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_spawn(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Spawn<'arena>, ParseError> {
        Ok(Spawn {
            spawn: self.expect_keyword(state, T!["spawn"])?,
            block: self.parse_block(state)?,
        })
    }
}
