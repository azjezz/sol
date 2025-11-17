use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_try(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Try<'arena>, ParseError> {
        Ok(Try {
            r#try: self.expect_keyword(state, T!["try"])?,
            block: self.parse_block(state)?,
            catch_clauses: {
                let mut catch_clauses = Vec::new_in(self.arena);
                while let Some(clause) = self.parse_optional_try_catch_clause(state)? {
                    catch_clauses.push(clause);
                }

                Sequence::new(catch_clauses)
            },
            finally_clause: self.parse_optional_try_finally_clause(state)?,
        })
    }

    pub(crate) fn parse_optional_try_catch_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<TryCatchClause<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["catch"]) => {
                let catch = self.expect_any_keyword(state)?;
                let left_parenthesis = self.expect_span(state, T!["("])?;
                let hint = self.parse_type_hint(state)?;
                let variable = match state.cursor.peek()?.kind {
                    T!["$variable"] => Some(self.parse_variable(state)?),
                    _ => None,
                };
                let right_parenthesis = self.expect_span(state, T![")"])?;
                let block = self.parse_block(state)?;

                Some(TryCatchClause {
                    catch,
                    left_parenthesis,
                    hint,
                    variable,
                    right_parenthesis,
                    block,
                })
            }
            _ => None,
        })
    }

    pub(crate) fn parse_optional_try_finally_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<TryFinallyClause<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["finally"]) => Some(TryFinallyClause {
                finally: self.expect_any_keyword(state)?,
                block: self.parse_block(state)?,
            }),
            _ => None,
        })
    }
}
