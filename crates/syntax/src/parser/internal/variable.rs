use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_variable(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Variable<'arena>, ParseError> {
        let token = state.cursor.eat(T!["$variable"])?;

        Ok(Variable {
            span: token.span,
            name: token.value,
        })
    }
}
