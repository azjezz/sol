use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_foreach(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Foreach<'arena>, ParseError> {
        Ok(Foreach {
            foreach: self.expect_keyword(state, T!["foreach"])?,
            left_parenthesis: self.maybe_expect(state, T!["("])?.map(|t| t.span),
            expression: {
                let expression = self.parse_expression(state)?;

                self.arena.alloc(expression)
            },
            r#as: self.expect_keyword(state, T!["as"])?,
            target: self.parse_foreach_target(state)?,
            right_parenthesis: self.maybe_expect(state, T![")"])?.map(|t| t.span),
            body: {
                let stmt = self.parse_statement(state)?;

                self.arena.alloc(stmt)
            },
        })
    }

    pub(crate) fn parse_foreach_target(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<ForeachTarget<'arena>, ParseError> {
        let key_or_value = {
            let expression = self.parse_expression(state)?;

            self.arena.alloc(expression)
        };

        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["=>"]) => ForeachTarget::KeyValue(ForeachKeyValueTarget {
                key: key_or_value,
                double_arrow: state.cursor.consume()?.span,
                value: {
                    let expression = self.parse_expression(state)?;

                    self.arena.alloc(expression)
                },
            }),
            _ => ForeachTarget::Value(ForeachValueTarget {
                value: key_or_value,
            }),
        })
    }
}
