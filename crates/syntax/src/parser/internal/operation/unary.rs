use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};
use crate::token::GetPrecedence;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_unary_prefix_operation(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<UnaryPrefix<'arena>, ParseError> {
        let token = state.cursor.consume()?;

        let operator = match token.kind {
            T!["!"] => UnaryPrefixOperator::Not(token.span),
            T!["~"] => UnaryPrefixOperator::BitwiseNot(token.span),
            T!["-"] => UnaryPrefixOperator::Negation(token.span),
            T!["+"] => UnaryPrefixOperator::Plus(token.span),
            T!["++"] => UnaryPrefixOperator::PreIncrement(token.span),
            T!["--"] => UnaryPrefixOperator::PreDecrement(token.span),
            _ => {
                return Err(self.unexpected(
                    state,
                    Some(token),
                    T!["!", "~", "-", "+", "++", "--"],
                ));
            }
        };

        let operand = self.parse_expression_with_precedence(state, operator.precedence())?;

        Ok(UnaryPrefix {
            operator,
            operand: self.arena.alloc(operand),
        })
    }
}
