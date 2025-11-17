use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};
use crate::token::Precedence;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_yield(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Yield<'arena>, ParseError> {
        let r#yield = self.expect_keyword(state, T!["yield"])?;

        Ok(match state.cursor.peek()?.kind {
            T![";"] => Yield::Value(YieldValue {
                r#yield,
                value: None,
            }),
            T!["from"] => Yield::From(YieldFrom {
                r#yield,
                from: self.expect_keyword(state, T!["from"])?,
                iterator: {
                    let expr =
                        self.parse_expression_with_precedence(state, Precedence::YieldFrom)?;

                    self.arena.alloc(expr)
                },
            }),
            _ => {
                let key_or_value =
                    self.parse_expression_with_precedence(state, Precedence::Yield)?;

                if matches!(state.cursor.lookahead(0)?.map(|t| t.kind), Some(T!["=>"])) {
                    Yield::Pair(YieldPair {
                        r#yield,
                        key: self.arena.alloc(key_or_value),
                        arrow: self.expect_span(state, T!["=>"])?,
                        value: {
                            let expr =
                                self.parse_expression_with_precedence(state, Precedence::Yield)?;

                            self.arena.alloc(expr)
                        },
                    })
                } else {
                    Yield::Value(YieldValue {
                        r#yield,
                        value: Some(self.arena.alloc(key_or_value)),
                    })
                }
            }
        })
    }
}
