use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};
use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_modifier_sequence(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Sequence<'arena, Modifier<'arena>>, ParseError> {
        let mut modifiers = Vec::new_in(self.arena);
        while let Some(modifier) = self.parse_optional_modifier(state)? {
            modifiers.push(modifier);
        }

        Ok(Sequence::new(modifiers))
    }

    pub(crate) fn parse_optional_modifier(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<Modifier<'arena>>, ParseError> {
        Ok(Some(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["public"]) => Modifier::Public(self.expect_any_keyword(state)?),
            Some(T!["protected"]) => Modifier::Protected(self.expect_any_keyword(state)?),
            Some(T!["private"]) => Modifier::Private(self.expect_any_keyword(state)?),
            Some(T!["static"]) => Modifier::Static(self.expect_any_keyword(state)?),
            Some(T!["final"]) => Modifier::Final(self.expect_any_keyword(state)?),
            Some(T!["abstract"]) => Modifier::Abstract(self.expect_any_keyword(state)?),
            Some(T!["readonly"]) => Modifier::Readonly(self.expect_any_keyword(state)?),
            _ => return Ok(None),
        }))
    }
}
