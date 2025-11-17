use bumpalo::collections::Vec;

use sol_source::HasSourceId;

use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_use(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Use<'arena>, ParseError> {
        Ok(Use {
            r#use: self.expect_keyword(state, T!["use"])?,
            items: self.parse_use_items(state)?,
            semicolon: self.expect_span(state, T![";"])?,
        })
    }

    pub(crate) fn parse_use_items(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<UseItems<'arena>, ParseError> {
        let next = state.cursor.peek()?.kind;

        Ok(match next {
            T!["const" | "function"] => match state.cursor.lookahead(2)?.map(|token| token.kind) {
                Some(T!["\\"]) => UseItems::TypedList(self.parse_typed_use_item_list(state)?),
                _ => UseItems::TypedSequence(self.parse_typed_use_item_sequence(state)?),
            },
            _ => match state.cursor.lookahead(1)?.map(|token| token.kind) {
                Some(T!["\\"]) => UseItems::MixedList(self.parse_mixed_use_item_list(state)?),
                _ => UseItems::Sequence(self.parse_use_item_sequence(state)?),
            },
        })
    }

    pub(crate) fn parse_use_item_sequence(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<UseItemSequence<'arena>, ParseError> {
        let start = state.cursor.peek()?.span.start();

        let mut items = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);
        loop {
            items.push(self.parse_use_item(state)?);

            match self.maybe_expect(state, T![","])? {
                Some(comma) => {
                    commas.push(comma);
                }
                None => break,
            }
        }

        Ok(UseItemSequence {
            source_id: state.cursor.source_id(),
            start,
            items: TokenSeparatedSequence::new(items, commas),
        })
    }

    pub(crate) fn parse_typed_use_item_sequence(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<TypedUseItemSequence<'arena>, ParseError> {
        let r#type = self.parse_use_type(state)?;
        let mut items = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);
        loop {
            items.push(self.parse_use_item(state)?);

            match self.maybe_expect(state, T![","])? {
                Some(comma) => {
                    commas.push(comma);
                }
                None => break,
            }
        }

        Ok(TypedUseItemSequence {
            r#type,
            items: TokenSeparatedSequence::new(items, commas),
        })
    }

    pub(crate) fn parse_typed_use_item_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<TypedUseItemList<'arena>, ParseError> {
        let r#type = self.parse_use_type(state)?;
        let namespace = self.parse_identifier(state)?;
        let namespace_separator = self.expect_span(state, T!["\\"])?;
        let left_brace = self.expect_span(state, T!["{"])?;
        let mut items = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);
        loop {
            let next = state.cursor.peek()?;
            if matches!(next.kind, T!["}"]) {
                break;
            }

            items.push(self.parse_use_item(state)?);

            match self.maybe_expect(state, T![","])? {
                Some(comma) => {
                    commas.push(comma);
                }
                None => break,
            }
        }
        let right_brace = self.expect_span(state, T!["}"])?;

        Ok(TypedUseItemList {
            r#type,
            namespace,
            namespace_separator,
            left_brace,
            items: TokenSeparatedSequence::new(items, commas),
            right_brace,
        })
    }

    pub(crate) fn parse_mixed_use_item_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<MixedUseItemList<'arena>, ParseError> {
        let namespace = self.parse_identifier(state)?;
        let namespace_separator = self.expect_span(state, T!["\\"])?;
        let left_brace = self.expect_span(state, T!["{"])?;
        let mut items = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);
        loop {
            let next = state.cursor.peek()?;
            if matches!(next.kind, T!["}"]) {
                break;
            }

            items.push(self.parse_maybe_typed_use_item(state)?);

            match self.maybe_expect(state, T![","])? {
                Some(comma) => {
                    commas.push(comma);
                }
                None => break,
            }
        }
        let right_brace = self.expect_span(state, T!["}"])?;

        Ok(MixedUseItemList {
            namespace,
            namespace_separator,
            left_brace,
            items: TokenSeparatedSequence::new(items, commas),
            right_brace,
        })
    }

    pub(crate) fn parse_maybe_typed_use_item(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<MaybeTypedUseItem<'arena>, ParseError> {
        Ok(MaybeTypedUseItem {
            r#type: self.parse_optional_use_type(state)?,
            item: self.parse_use_item(state)?,
        })
    }

    pub(crate) fn parse_optional_use_type(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<UseType<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["function"]) => Some(UseType::Function(self.expect_any_keyword(state)?)),
            Some(T!["const"]) => Some(UseType::Const(self.expect_any_keyword(state)?)),
            _ => None,
        })
    }

    pub(crate) fn parse_use_type(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<UseType<'arena>, ParseError> {
        let next = state.cursor.peek()?;

        Ok(match next.kind {
            T!["function"] => UseType::Function(self.expect_any_keyword(state)?),
            T!["const"] => UseType::Const(self.expect_any_keyword(state)?),
            _ => {
                return Err(self.unexpected(state, Some(next), T!["function", "const"]));
            }
        })
    }

    pub(crate) fn parse_use_item(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<UseItem<'arena>, ParseError> {
        Ok(UseItem {
            name: self.parse_identifier(state)?,
            alias: self.parse_optional_use_item_alias(state)?,
        })
    }

    pub(crate) fn parse_optional_use_item_alias(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<UseItemAlias<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["as"]) => Some(self.parse_use_item_alias(state)?),
            _ => None,
        })
    }

    pub(crate) fn parse_use_item_alias(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<UseItemAlias<'arena>, ParseError> {
        let r#as = self.expect_keyword(state, T!["as"])?;
        let identifier = self.parse_local_identifier(state)?;

        Ok(UseItemAlias { r#as, identifier })
    }
}
