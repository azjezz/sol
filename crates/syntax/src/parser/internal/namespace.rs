use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_namespace(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Namespace<'arena>, ParseError> {
        let namespace = self.expect_keyword(state, T!["namespace"])?;
        let name = match state.cursor.peek()?.kind {
            T![";" | "{"] => None,
            _ => Some(self.parse_identifier(state)?),
        };
        let body = self.parse_namespace_body(state)?;

        Ok(Namespace {
            namespace,
            name,
            body,
        })
    }

    pub(crate) fn parse_namespace_body(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<NamespaceBody<'arena>, ParseError> {
        let next = state.cursor.peek()?;
        match next.kind {
            T!["{"] => Ok(NamespaceBody::BraceDelimited(self.parse_block(state)?)),
            _ => Ok(NamespaceBody::Implicit(
                self.parse_namespace_implicit_body(state)?,
            )),
        }
    }

    pub(crate) fn parse_namespace_implicit_body(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<NamespaceImplicitBody<'arena>, ParseError> {
        let semicolon = self.expect_span(state, T![";"])?;
        let mut statements = Vec::new_in(self.arena);
        loop {
            let next = state.cursor.lookahead(0)?.map(|t| t.kind);
            if matches!(next, None | Some(T!["namespace"])) {
                break;
            }

            statements.push(self.parse_statement(state)?);
        }

        Ok(NamespaceImplicitBody {
            semicolon,
            statements: Sequence::new(statements),
        })
    }
}
