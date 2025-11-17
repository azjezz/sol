use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

pub mod do_while;
pub mod r#for;
pub mod foreach;
pub mod r#while;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_continue(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Continue<'arena>, ParseError> {
        Ok(Continue {
            r#continue: self.expect_keyword(state, T!["continue"])?,
            level: if !matches!(state.cursor.peek()?.kind, T![";"]) {
                Some(self.parse_expression(state)?)
            } else {
                None
            },
            semicolon: self.expect_span(state, T![";"])?,
        })
    }

    pub(crate) fn parse_break(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Break<'arena>, ParseError> {
        Ok(Break {
            r#break: self.expect_keyword(state, T!["break"])?,
            level: if !matches!(state.cursor.peek()?.kind, T![";"]) {
                Some(self.parse_expression(state)?)
            } else {
                None
            },
            semicolon: self.expect_span(state, T![";"])?,
        })
    }
}
