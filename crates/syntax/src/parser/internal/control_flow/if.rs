use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_if(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<If<'arena>, ParseError> {
        Ok(If {
            r#if: self.expect_keyword(state, T!["if"])?,
            left_parenthesis: self.maybe_expect(state, T!["("])?.map(|t| t.span),
            condition: {
                let expression = self.parse_expression(state)?;
                self.arena.alloc(expression)
            },
            right_parenthesis: self.maybe_expect(state, T![")"])?.map(|t| t.span),
            body: self.parse_if_body(state)?,
        })
    }

    pub(crate) fn parse_if_body(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<IfBody<'arena>, ParseError> {
        Ok(IfBody {
            statement: {
                let statement = self.parse_statement(state)?;
                self.arena.alloc(statement)
            },
            else_clause: self.parse_optional_if_else_clause(state)?,
        })
    }

    pub(crate) fn parse_optional_if_else_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<IfElseClause<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["else"]) => Some(self.parse_if_else_clause(state)?),
            _ => None,
        })
    }

    pub(crate) fn parse_if_else_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<IfElseClause<'arena>, ParseError> {
        Ok(IfElseClause {
            r#else: self.expect_keyword(state, T!["else"])?,
            statement: {
                let statement = self.parse_statement(state)?;
                self.arena.alloc(statement)
            },
        })
    }
}
