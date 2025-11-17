use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::argument::ArgumentList;
use crate::ast::ast::identifier::Identifier;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct AttributeList<'arena> {
    pub hash_left_bracket: Span,
    pub attributes: TokenSeparatedSequence<'arena, Attribute<'arena>>,
    pub right_bracket: Span,
}

/// Represents a single attribute.
///
/// Example: `Foo` in `#[Foo]`, `Bar(1)` in `#[Bar(1)]`
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Attribute<'arena> {
    pub name: Identifier<'arena>,
    pub argument_list: Option<ArgumentList<'arena>>,
}

impl HasSpan for AttributeList<'_> {
    fn span(&self) -> Span {
        self.hash_left_bracket.encompass(&self.right_bracket)
    }
}

impl HasSpan for Attribute<'_> {
    fn span(&self) -> Span {
        if let Some(arguments) = &self.argument_list {
            self.name.span().encompass(&arguments.span())
        } else {
            self.name.span()
        }
    }
}
