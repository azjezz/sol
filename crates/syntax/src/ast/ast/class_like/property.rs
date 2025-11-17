use serde::Serialize;
use strum::Display;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::attribute::AttributeList;
use crate::ast::ast::expression::Expression;
use crate::ast::ast::modifier::Modifier;
use crate::ast::ast::type_hint::TypeHint;
use crate::ast::ast::variable::Variable;
use crate::ast::sequence::Sequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Property<'arena> {
    pub attribute_lists: Sequence<'arena, AttributeList<'arena>>,
    pub modifiers: Sequence<'arena, Modifier<'arena>>,
    pub hint: TypeHint<'arena>,
    pub item: PropertyItem<'arena>,
    pub semicolon: Span,
}

/// Represents a property item in a class-like property declaration in PHP.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum PropertyItem<'arena> {
    Abstract(PropertyAbstractItem<'arena>),
    Concrete(PropertyConcreteItem<'arena>),
}

/// Represents an abstract property item in a class-like property declaration in PHP.
///
/// # Examples
///
/// ```php
/// <?php
///
/// class Example {
///    public $foo;
/// }
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct PropertyAbstractItem<'arena> {
    pub variable: Variable<'arena>,
}

/// Represents a concrete property item in a class-like property declaration.
///
/// # Examples
///
/// ```php
/// <?php
///
/// class Example {
///   public $foo = 42;
/// }
/// ```
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct PropertyConcreteItem<'arena> {
    pub variable: Variable<'arena>,
    pub equals: Span,
    pub value: Expression<'arena>,
}

impl<'arena> PropertyItem<'arena> {
    pub fn variable(&self) -> &Variable<'arena> {
        match &self {
            PropertyItem::Abstract(item) => &item.variable,
            PropertyItem::Concrete(item) => &item.variable,
        }
    }
}

impl HasSpan for Property<'_> {
    fn span(&self) -> Span {
        if let Some(attribute_list) = self.attribute_lists.first() {
            return attribute_list.span().encompass(&self.semicolon);
        }

        if let Some(modifier) = self.modifiers.first_span() {
            return modifier.encompass(&self.semicolon);
        }

        self.hint.span().encompass(&self.semicolon)
    }
}

impl HasSpan for PropertyItem<'_> {
    fn span(&self) -> Span {
        match self {
            PropertyItem::Abstract(item) => item.span(),
            PropertyItem::Concrete(item) => item.span(),
        }
    }
}

impl HasSpan for PropertyAbstractItem<'_> {
    fn span(&self) -> Span {
        self.variable.span()
    }
}

impl HasSpan for PropertyConcreteItem<'_> {
    fn span(&self) -> Span {
        self.variable.span().encompass(&self.value.span())
    }
}
