use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::type_hint::template::GenericIdentifier;
use crate::ast::ast::type_hint::template::TypeArgumentList;
use crate::ast::sequence::TokenSeparatedSequence;

use bumpalo::collections::Vec;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub enum TypeHint<'arena> {
    // Primitive types
    Null(Keyword<'arena>),
    Bool(Keyword<'arena>),
    Int(Keyword<'arena>),
    Uint(Keyword<'arena>),
    Float(Keyword<'arena>),
    String(Keyword<'arena>),
    Char(Keyword<'arena>),

    // Special types
    Void(Keyword<'arena>),
    Never(Keyword<'arena>),
    Mixed(Keyword<'arena>),

    // Contextual types
    Static(Keyword<'arena>),
    Self_(Keyword<'arena>),

    // Composite types with type arguments
    Vec(Keyword<'arena>, TypeArgumentList<'arena>),
    Dict(Keyword<'arena>, TypeArgumentList<'arena>),

    // User-defined types (with optional type arguments)
    Identifier(GenericIdentifier<'arena>),

    // Type operators
    Union(Vec<'arena, TypeHint<'arena>>),
    Intersection(Vec<'arena, TypeHint<'arena>>),

    // Tuple types
    Tuple {
        left_parenthesis: Span,
        hints: TokenSeparatedSequence<'arena, TypeHint<'arena>>,
        right_parenthesis: Span,
    },

    // Function types: (fn(param_hints): return_hint)
    Function {
        left_parenthesis: Span,
        r#fn: Keyword<'arena>,
        parameters_left_parenthesis: Span,
        parameters: TokenSeparatedSequence<'arena, FunctionTypeParameter<'arena>>,
        parameters_right_parenthesis: Span,
        colon: Span,
        return_type: &'arena TypeHint<'arena>,
        right_parenthesis: Span,
    },

    // Parenthesized (for precedence)
    Parenthesized {
        left_parenthesis: Span,
        hint: &'arena TypeHint<'arena>,
        right_parenthesis: Span,
    },
}

// Function type parameter (supports variadic with ... prefix)
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct FunctionTypeParameter<'arena> {
    pub variadic: Option<Span>, // ... prefix
    pub hint: TypeHint<'arena>,
}

impl HasSpan for TypeHint<'_> {
    fn span(&self) -> Span {
        match self {
            TypeHint::Null(keyword)
            | TypeHint::Bool(keyword)
            | TypeHint::Int(keyword)
            | TypeHint::Uint(keyword)
            | TypeHint::Float(keyword)
            | TypeHint::String(keyword)
            | TypeHint::Char(keyword)
            | TypeHint::Void(keyword)
            | TypeHint::Never(keyword)
            | TypeHint::Mixed(keyword)
            | TypeHint::Static(keyword)
            | TypeHint::Self_(keyword) => keyword.span(),

            TypeHint::Vec(keyword, type_arguments) | TypeHint::Dict(keyword, type_arguments) => {
                keyword.span().encompass(&type_arguments.span())
            }

            TypeHint::Identifier(ident) => ident.span(),

            TypeHint::Union(hints) | TypeHint::Intersection(hints) => {
                if hints.is_empty() {
                    Span::zero()
                } else {
                    hints
                        .first()
                        .unwrap()
                        .span()
                        .encompass(&hints.last().unwrap().span())
                }
            }

            TypeHint::Tuple {
                left_parenthesis,
                right_parenthesis,
                ..
            } => left_parenthesis.encompass(right_parenthesis),

            TypeHint::Function {
                left_parenthesis,
                right_parenthesis,
                ..
            } => left_parenthesis.encompass(right_parenthesis),

            TypeHint::Parenthesized {
                left_parenthesis,
                right_parenthesis,
                ..
            } => left_parenthesis.encompass(right_parenthesis),
        }
    }
}

impl HasSpan for FunctionTypeParameter<'_> {
    fn span(&self) -> Span {
        if let Some(variadic) = &self.variadic {
            variadic.encompass(&self.hint.span())
        } else {
            self.hint.span()
        }
    }
}
