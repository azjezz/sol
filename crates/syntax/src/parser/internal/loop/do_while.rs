use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_do_while(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<DoWhile<'arena>, ParseError> {
        Ok(DoWhile {
            r#do: self.expect_keyword(state, T!["do"])?,
            statement: {
                let inner = self.parse_statement(state)?;

                self.arena.alloc(inner)
            },
            r#while: self.expect_keyword(state, T!["while"])?,
            left_parenthesis: self.maybe_expect(state, T!["("])?.map(|t| t.span),
            condition: {
                let inner = self.parse_expression(state)?;

                self.arena.alloc(inner)
            },
            right_parenthesis: self.maybe_expect(state, T![")"])?.map(|t| t.span),
            semicolon: self.expect_span(state, T![";"])?,
        })
    }
}
