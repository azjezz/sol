use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_match(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Match<'arena>, ParseError> {
        Ok(Match {
            r#match: self.expect_keyword(state, T!["match"])?,
            left_parenthesis: self.maybe_expect(state, T!["("])?.map(|t| t.span),
            expression: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
            right_parenthesis: self.maybe_expect(state, T![")"])?.map(|t| t.span),
            left_brace: self.expect_span(state, T!["{"])?,
            arms: {
                let mut arms = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.peek()?.kind, T!["}"]) {
                        break;
                    }

                    arms.push(self.parse_match_arm(state)?);

                    match state.cursor.peek()?.kind {
                        T![","] => {
                            commas.push(state.cursor.consume()?);
                        }
                        _ => {
                            break;
                        }
                    }
                }

                TokenSeparatedSequence::new(arms, commas)
            },
            right_brace: self.expect_span(state, T!["}"])?,
        })
    }

    pub(crate) fn parse_match_arm(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<MatchArm<'arena>, ParseError> {
        Ok(match state.cursor.peek()?.kind {
            T!["default"] => MatchArm::Default(self.parse_match_default_arm(state)?),
            _ => MatchArm::Expression(self.parse_match_expression_arm(state)?),
        })
    }

    pub(crate) fn parse_match_expression_arm(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<MatchExpressionArm<'arena>, ParseError> {
        Ok(MatchExpressionArm {
            conditions: {
                let mut conditions = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    if matches!(state.cursor.peek()?.kind, T!["=>"]) {
                        break;
                    }

                    conditions.push(self.parse_expression(state)?);

                    match state.cursor.peek()?.kind {
                        T![","] => {
                            commas.push(state.cursor.consume()?);
                        }
                        _ => {
                            break;
                        }
                    }
                }

                TokenSeparatedSequence::new(conditions, commas)
            },
            arrow: self.expect_span(state, T!["=>"])?,
            expression: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
        })
    }

    pub(crate) fn parse_match_default_arm(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<MatchDefaultArm<'arena>, ParseError> {
        Ok(MatchDefaultArm {
            default: self.expect_keyword(state, T!["default"])?,
            arrow: self.expect_span(state, T!["=>"])?,
            expression: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
        })
    }
}
