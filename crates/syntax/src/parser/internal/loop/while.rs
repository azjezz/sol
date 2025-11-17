use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_while(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<While<'arena>, ParseError> {
        Ok(While {
            r#while: self.expect_keyword(state, T!["while"])?,
            left_parenthesis: self.maybe_expect(state, T!["("])?.map(|t| t.span),
            condition: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
            right_parenthesis: self.maybe_expect(state, T![")"])?.map(|t| t.span),
            body: {
                let statement = self.parse_statement(state)?;

                self.arena.alloc(statement)
            },
        })
    }
}
