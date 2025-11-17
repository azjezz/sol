use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::expression::Expression;
use crate::ast::ast::keyword::Keyword;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct ArrayAccess<'arena> {
    pub array: &'arena Expression<'arena>,
    pub left_bracket: Span,
    pub index: &'arena Expression<'arena>,
    pub right_bracket: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct ArrayAppend<'arena> {
    pub array: &'arena Expression<'arena>,
    pub left_bracket: Span,
    pub right_bracket: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct VecArray<'arena> {
    pub vec: Keyword<'arena>,
    pub left_bracket: Span,
    pub elements: TokenSeparatedSequence<'arena, VecElement<'arena>>,
    pub right_bracket: Span,
}

/// Represents a Sol dict (key-value map), defined using `dict` keyword and square brackets `[]`.
///
/// # Example:
///
/// ```sol
/// dict[1 => 'one', 2 => 'two']
/// dict['key' => 'value']
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct DictArray<'arena> {
    pub dict: Keyword<'arena>,
    pub left_bracket: Span,
    pub elements: TokenSeparatedSequence<'arena, DictElement<'arena>>,
    pub right_bracket: Span,
}

/// Represents a vec element (sequential array element).
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum VecElement<'arena> {
    Value(ValueArrayElement<'arena>),
    Variadic(VariadicArrayElement<'arena>),
}

/// Represents a dict element (key-value pair).
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum DictElement<'arena> {
    KeyValue(KeyValueArrayElement<'arena>),
    Variadic(VariadicArrayElement<'arena>),
}

/// Represents a key-value pair in an array.
///
/// # Example:
///
/// ```php
/// <?php
///
/// $arr = [
///   1 => 'orange',
/// ];
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct KeyValueArrayElement<'arena> {
    pub key: &'arena Expression<'arena>,
    pub double_arrow: Span,
    pub value: &'arena Expression<'arena>,
}

/// Represents a value in an array.
///
/// # Example:
///
/// ```php
/// <?php
///
/// $arr = [
///   'orange',
/// ];
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct ValueArrayElement<'arena> {
    pub value: &'arena Expression<'arena>,
}

/// Represents a variadic array element.
///
/// # Example:
///
/// ```
/// $arr = vec[...$other];
/// ```
///
/// or
/// ```
/// $arr = dict[...$other];
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct VariadicArrayElement<'arena> {
    pub ellipsis: Span,
    pub value: &'arena Expression<'arena>,
}

impl HasSpan for ArrayAccess<'_> {
    fn span(&self) -> Span {
        self.array.span().encompass(&self.right_bracket)
    }
}

impl HasSpan for ArrayAppend<'_> {
    fn span(&self) -> Span {
        self.array.span().encompass(&self.right_bracket)
    }
}

impl HasSpan for VecArray<'_> {
    fn span(&self) -> Span {
        self.vec.span().encompass(&self.right_bracket)
    }
}

impl HasSpan for DictArray<'_> {
    fn span(&self) -> Span {
        self.dict.span().encompass(&self.right_bracket)
    }
}

impl HasSpan for VecElement<'_> {
    fn span(&self) -> Span {
        match self {
            VecElement::Value(element) => element.span(),
            VecElement::Variadic(element) => element.span(),
        }
    }
}

impl HasSpan for DictElement<'_> {
    fn span(&self) -> Span {
        match self {
            DictElement::KeyValue(element) => element.span(),
            DictElement::Variadic(element) => element.span(),
        }
    }
}

impl HasSpan for KeyValueArrayElement<'_> {
    fn span(&self) -> Span {
        self.key.span().encompass(&self.value.span())
    }
}

impl HasSpan for ValueArrayElement<'_> {
    fn span(&self) -> Span {
        self.value.span()
    }
}

impl HasSpan for VariadicArrayElement<'_> {
    fn span(&self) -> Span {
        self.ellipsis.encompass(&self.value.span())
    }
}
