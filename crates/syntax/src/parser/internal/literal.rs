use ordered_float::OrderedFloat;

use crate::internal::parse_literal_float;
use crate::internal::parse_literal_integer;
use crate::internal::parse_literal_string_in;

use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_literal(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Literal<'arena>, ParseError> {
        let token = state.cursor.consume()?;

        Ok(match &token.kind {
            T![LiteralFloat] => Literal::Float(LiteralFloat {
                span: token.span,
                raw: token.value,
                value: OrderedFloat(parse_literal_float(token.value).unwrap_or_else(|| {
                    unreachable!(
                        "lexer generated invalid float `{}`; this should never happen.",
                        token.value
                    )
                })),
            }),
            T![LiteralInteger] => Literal::Integer(LiteralInteger {
                span: token.span,
                raw: token.value,
                value: parse_literal_integer(token.value),
            }),
            T!["true"] => Literal::True(crate::parser::to_keyword(token)),
            T!["false"] => Literal::False(crate::parser::to_keyword(token)),
            T!["null"] => Literal::Null(crate::parser::to_keyword(token)),
            T![LiteralString] => Literal::String(LiteralString {
                kind: Some(if token.value.starts_with('"') {
                    LiteralStringKind::DoubleQuoted
                } else {
                    LiteralStringKind::SingleQuoted
                }),
                span: token.span,
                raw: token.value,
                value: parse_literal_string_in(self.arena, token.value, None, true),
            }),
            T![PartialLiteralString] => {
                let kind = if token.value.starts_with('"') {
                    LiteralStringKind::DoubleQuoted
                } else {
                    LiteralStringKind::SingleQuoted
                };

                return Err(ParseError::UnclosedLiteralString(kind, token.span));
            }
            _ => {
                return Err(self.unexpected(
                    state,
                    Some(token),
                    T![
                        "true",
                        "false",
                        "null",
                        LiteralFloat,
                        LiteralInteger,
                        LiteralString,
                        PartialLiteralString
                    ],
                ));
            }
        })
    }
}
