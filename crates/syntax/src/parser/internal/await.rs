use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_await(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Await<'arena>, ParseError> {
        Ok(Await {
            r#await: self.expect_keyword(state, T!["await"])?,
            expression: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
        })
    }
}
