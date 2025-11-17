use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::attribute::AttributeList;
use crate::ast::ast::expression::Expression;
use crate::ast::ast::modifier::Modifier;
use crate::ast::ast::type_hint::TypeHint;
use crate::ast::ast::variable::Variable;
use crate::ast::sequence::Sequence;
use crate::ast::sequence::TokenSeparatedSequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct FunctionLikeParameterList<'arena> {
    pub left_parenthesis: Span,
    pub parameters: TokenSeparatedSequence<'arena, FunctionLikeParameter<'arena>>,
    pub right_parenthesis: Span,
}

/// Represents a function-like parameter in Sol.
///
/// Example: `int $foo`, `bool ...$baz`, `mixed $qux = null`
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct FunctionLikeParameter<'arena> {
    pub attribute_lists: Sequence<'arena, AttributeList<'arena>>,
    pub modifiers: Sequence<'arena, Modifier<'arena>>,
    pub hint: TypeHint<'arena>,
    pub ellipsis: Option<Span>,
    pub variable: Variable<'arena>,
    pub default_value: Option<FunctionLikeParameterDefaultValue<'arena>>,
}

/// Represents the default value of a function-like parameter.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct FunctionLikeParameterDefaultValue<'arena> {
    pub equals: Span,
    pub value: Expression<'arena>,
}

impl FunctionLikeParameter<'_> {
    /// Returns whether the parameter is a promoted property.
    ///
    /// A promoted property is a property that is declared in a constructor parameter list.
    ///
    /// A parameter is considered a promoted property if it has at least one modifier.
    pub fn is_promoted_property(&self) -> bool {
        !self.modifiers.is_empty()
    }

    #[inline]
    pub const fn is_variadic(&self) -> bool {
        self.ellipsis.is_some()
    }
}

impl HasSpan for FunctionLikeParameterList<'_> {
    fn span(&self) -> Span {
        self.left_parenthesis.encompass(&self.right_parenthesis)
    }
}

impl HasSpan for FunctionLikeParameter<'_> {
    fn span(&self) -> Span {
        let right = self.default_value.as_ref().map_or_else(
            || self.variable.span(),
            |default_value| default_value.span(),
        );

        if let Some(attribute) = self.attribute_lists.first() {
            return attribute.span().encompass(&right);
        }

        if let Some(modifier) = self.modifiers.first() {
            return modifier.span().encompass(&right);
        }

        let left = self.hint.span();

        if let Some(ellipsis) = self.ellipsis {
            return left.encompass(&ellipsis).encompass(&right);
        }

        left.encompass(&right)
    }
}

impl HasSpan for FunctionLikeParameterDefaultValue<'_> {
    fn span(&self) -> Span {
        self.equals.encompass(&self.value.span())
    }
}
