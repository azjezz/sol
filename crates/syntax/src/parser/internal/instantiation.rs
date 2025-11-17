use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use crate::token::Precedence;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_instantiation(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Instantiation<'arena>, ParseError> {
        Ok(Instantiation {
            new: self.expect_keyword(state, T!["new"])?,
            class: {
                let expression = self.parse_expression_with_precedence(state, Precedence::New)?;

                self.arena.alloc(expression)
            },
            type_arguments: self.parse_optional_turbofish_type_arguments(state)?,
            argument_list: self.parse_optional_argument_list(state)?,
        })
    }
}
