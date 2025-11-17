use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::identifier::Identifier;
use crate::ast::ast::identifier::LocalIdentifier;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::type_hint::hint::TypeHint;
use crate::ast::sequence::TokenSeparatedSequence;

// For type parameter declarations (class Foo<T, U>)
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TypeParameterList<'arena> {
    pub left_angle: Span,
    pub parameters: TokenSeparatedSequence<'arena, TypeParameter<'arena>>,
    pub right_angle: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TypeParameter<'arena> {
    pub variance: Option<TypeParameterVariance>,
    pub name: LocalIdentifier<'arena>,
    pub constraint: Option<TypeParameterConstraint<'arena>>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TypeParameterVariance {
    pub plus: Span, // +T for covariance
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TypeParameterConstraint<'arena> {
    pub r#as: Keyword<'arena>,
    pub hint: TypeHint<'arena>,
}

// For type arguments in usage (Foo<int, string>)
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TypeArgumentList<'arena> {
    pub left_angle: Span,
    pub hints: TokenSeparatedSequence<'arena, TypeHint<'arena>>,
    pub right_angle: Span,
}

// For generic identifiers (Foo<T> in type position)
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct GenericIdentifier<'arena> {
    pub identifier: Identifier<'arena>,
    pub type_arguments: Option<TypeArgumentList<'arena>>,
}

impl HasSpan for TypeParameterList<'_> {
    fn span(&self) -> Span {
        self.left_angle.encompass(&self.right_angle)
    }
}

impl HasSpan for TypeParameter<'_> {
    fn span(&self) -> Span {
        let start = if let Some(variance) = &self.variance {
            variance.plus
        } else {
            self.name.span()
        };

        if let Some(constraint) = &self.constraint {
            start.encompass(&constraint.span())
        } else {
            start.encompass(&self.name.span())
        }
    }
}

impl HasSpan for TypeParameterVariance {
    fn span(&self) -> Span {
        self.plus
    }
}

impl HasSpan for TypeParameterConstraint<'_> {
    fn span(&self) -> Span {
        self.r#as.span().encompass(&self.hint.span())
    }
}

impl HasSpan for TypeArgumentList<'_> {
    fn span(&self) -> Span {
        self.left_angle.encompass(&self.right_angle)
    }
}

impl HasSpan for GenericIdentifier<'_> {
    fn span(&self) -> Span {
        if let Some(type_arguments) = &self.type_arguments {
            self.identifier.span().encompass(&type_arguments.span())
        } else {
            self.identifier.span()
        }
    }
}
