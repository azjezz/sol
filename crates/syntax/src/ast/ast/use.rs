use serde::Serialize;
use strum::Display;

use sol_source::HasSourceId;
use sol_source::SourceId;
use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::identifier::Identifier;
use crate::ast::ast::identifier::LocalIdentifier;
use crate::ast::ast::keyword::Keyword;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Use<'arena> {
    pub r#use: Keyword<'arena>,
    pub items: UseItems<'arena>,
    pub semicolon: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum UseItems<'arena> {
    Sequence(UseItemSequence<'arena>),
    TypedSequence(TypedUseItemSequence<'arena>),
    TypedList(TypedUseItemList<'arena>),
    MixedList(MixedUseItemList<'arena>),
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum UseType<'arena> {
    Function(Keyword<'arena>),
    Const(Keyword<'arena>),
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct UseItemSequence<'arena> {
    pub source_id: SourceId,
    pub start: u32,
    pub items: TokenSeparatedSequence<'arena, UseItem<'arena>>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TypedUseItemSequence<'arena> {
    pub r#type: UseType<'arena>,
    pub items: TokenSeparatedSequence<'arena, UseItem<'arena>>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TypedUseItemList<'arena> {
    pub r#type: UseType<'arena>,
    pub namespace: Identifier<'arena>,
    pub namespace_separator: Span,
    pub left_brace: Span,
    pub items: TokenSeparatedSequence<'arena, UseItem<'arena>>,
    pub right_brace: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct MixedUseItemList<'arena> {
    pub namespace: Identifier<'arena>,
    pub namespace_separator: Span,
    pub left_brace: Span,
    pub items: TokenSeparatedSequence<'arena, MaybeTypedUseItem<'arena>>,
    pub right_brace: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct MaybeTypedUseItem<'arena> {
    pub r#type: Option<UseType<'arena>>,
    pub item: UseItem<'arena>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct UseItem<'arena> {
    pub name: Identifier<'arena>,
    pub alias: Option<UseItemAlias<'arena>>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct UseItemAlias<'arena> {
    pub r#as: Keyword<'arena>,
    pub identifier: LocalIdentifier<'arena>,
}

impl UseType<'_> {
    #[inline]
    pub const fn is_function(&self) -> bool {
        matches!(self, UseType::Function(_))
    }

    #[inline]
    pub const fn is_const(&self) -> bool {
        matches!(self, UseType::Const(_))
    }
}

impl HasSpan for Use<'_> {
    fn span(&self) -> Span {
        self.r#use.span().encompass(&self.semicolon)
    }
}

impl HasSpan for UseItems<'_> {
    fn span(&self) -> Span {
        match self {
            UseItems::Sequence(items) => items.span(),
            UseItems::TypedSequence(items) => items.span(),
            UseItems::TypedList(items) => items.span(),
            UseItems::MixedList(items) => items.span(),
        }
    }
}

impl HasSpan for UseType<'_> {
    fn span(&self) -> Span {
        match self {
            UseType::Function(keyword) => keyword.span(),
            UseType::Const(keyword) => keyword.span(),
        }
    }
}

impl HasSpan for UseItemSequence<'_> {
    fn span(&self) -> Span {
        self.items.span(self.source_id, self.start)
    }
}

impl HasSpan for TypedUseItemSequence<'_> {
    fn span(&self) -> Span {
        let types_span = self.r#type.span();

        types_span.encompass(&self.items.span(types_span.source_id(), types_span.end()))
    }
}

impl HasSpan for TypedUseItemList<'_> {
    fn span(&self) -> Span {
        self.r#type.span().encompass(&self.right_brace)
    }
}

impl HasSpan for MixedUseItemList<'_> {
    fn span(&self) -> Span {
        self.namespace.span().encompass(&self.right_brace)
    }
}

impl HasSpan for MaybeTypedUseItem<'_> {
    fn span(&self) -> Span {
        if let Some(r#type) = &self.r#type {
            r#type.span().encompass(&self.item.span())
        } else {
            self.item.span()
        }
    }
}

impl HasSpan for UseItem<'_> {
    fn span(&self) -> Span {
        if let Some(alias) = &self.alias {
            self.name.span().encompass(&alias.span())
        } else {
            self.name.span()
        }
    }
}

impl HasSpan for UseItemAlias<'_> {
    fn span(&self) -> Span {
        self.r#as.span().encompass(&self.identifier.span())
    }
}
