use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_return(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Return<'arena>, ParseError> {
        Ok(Return {
            r#return: self.expect_keyword(state, T!["return"])?,
            value: if matches!(state.cursor.peek()?.kind, T![";"]) {
                None
            } else {
                Some(self.parse_expression(state)?)
            },
            semicolon: self.expect_span(state, T![";"])?,
        })
    }
}
