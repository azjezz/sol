use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_async(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Async<'arena>, ParseError> {
        Ok(Async {
            r#async: self.expect_keyword(state, T!["async"])?,
            expression: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
        })
    }
}
