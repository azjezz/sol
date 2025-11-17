use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_identifier(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Identifier<'arena>, ParseError> {
        let token = state.cursor.peek()?;

        Ok(match &token.kind {
            T![QualifiedIdentifier] => {
                Identifier::Qualified(self.parse_qualified_identifier(state)?)
            }
            T![FullyQualifiedIdentifier] => {
                Identifier::FullyQualified(self.parse_fully_qualified_identifier(state)?)
            }
            _ => Identifier::Local(self.parse_local_identifier(state)?),
        })
    }

    pub(crate) fn parse_local_identifier(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<LocalIdentifier<'arena>, ParseError> {
        let token = state.cursor.consume()?;

        if !token.kind.is_identifier_maybe_reserved() {
            return Err(self.unexpected(state, Some(token), &[T![Identifier]]));
        }

        Ok(LocalIdentifier {
            span: token.span,
            value: token.value,
        })
    }

    pub(crate) fn parse_qualified_identifier(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<QualifiedIdentifier<'arena>, ParseError> {
        let token = state.cursor.eat(T![QualifiedIdentifier])?;

        Ok(QualifiedIdentifier {
            span: token.span,
            value: token.value,
        })
    }

    pub(crate) fn parse_fully_qualified_identifier(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<FullyQualifiedIdentifier<'arena>, ParseError> {
        let token = state.cursor.eat(T![FullyQualifiedIdentifier])?;

        Ok(FullyQualifiedIdentifier {
            span: token.span,
            value: token.value,
        })
    }
}
