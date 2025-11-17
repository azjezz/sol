use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_defer(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Defer<'arena>, ParseError> {
        Ok(Defer {
            defer: self.expect_keyword(state, T!["defer"])?,
            expression: {
                let expression = self.parse_expression(state)?;
                self.arena.alloc(expression)
            },
            semicolon: self.expect_span(state, T![";"])?,
        })
    }
}
