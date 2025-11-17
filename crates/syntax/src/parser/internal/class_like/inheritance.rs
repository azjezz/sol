use bumpalo::collections::Vec;

use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_optional_implements(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<Implements<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["implements"]) => Some(Implements {
                implements: self.expect_any_keyword(state)?,
                types: {
                    let mut types = Vec::new_in(self.arena);
                    let mut commas = Vec::new_in(self.arena);
                    loop {
                        types.push(self.parse_identifier(state)?);

                        match state.cursor.lookahead(0)?.map(|t| t.kind) {
                            Some(T![","]) => {
                                commas.push(state.cursor.consume()?);
                            }
                            _ => break,
                        }
                    }

                    TokenSeparatedSequence::new(types, commas)
                },
            }),
            _ => None,
        })
    }

    pub(crate) fn parse_optional_extends(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<Extends<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["extends"]) => Some(Extends {
                extends: self.expect_any_keyword(state)?,
                types: {
                    let mut types = Vec::new_in(self.arena);
                    let mut commas = Vec::new_in(self.arena);
                    loop {
                        types.push(self.parse_identifier(state)?);

                        match state.cursor.lookahead(0)?.map(|t| t.kind) {
                            Some(T![","]) => {
                                commas.push(state.cursor.consume()?);
                            }
                            _ => break,
                        }
                    }
                    TokenSeparatedSequence::new(types, commas)
                },
            }),
            _ => None,
        })
    }
}
