use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_function_like_return_type_hint(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<FunctionLikeReturnTypeHint<'arena>, ParseError> {
        Ok(FunctionLikeReturnTypeHint {
            colon: self.expect_span(state, T![":"])?,
            hint: self.parse_type_hint(state)?,
        })
    }
}
