use serde::Serialize;
use strum::Display;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::access::Access;
use crate::ast::ast::access::ClassConstantAccess;
use crate::ast::ast::access::ConstantAccess;
use crate::ast::ast::access::NullSafePropertyAccess;
use crate::ast::ast::access::PropertyAccess;
use crate::ast::ast::argument::Argument;
use crate::ast::ast::array::ArrayAccess;
use crate::ast::ast::array::ArrayAppend;
use crate::ast::ast::array::DictArray;
use crate::ast::ast::array::VecArray;
use crate::ast::ast::assignment::Assignment;
use crate::ast::ast::r#async::Async;
use crate::ast::ast::r#await::Await;
use crate::ast::ast::binary::Binary;
use crate::ast::ast::call::Call;
use crate::ast::ast::closure_creation::ClosureCreation;
use crate::ast::ast::concurrently::Concurrently;
use crate::ast::ast::conditional::Conditional;
use crate::ast::ast::control_flow::r#match::Match;
use crate::ast::ast::function_like::arrow_function::ArrowFunction;
use crate::ast::ast::function_like::closure::Closure;
use crate::ast::ast::identifier::Identifier;
use crate::ast::ast::instantiation::Instantiation;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::literal::Literal;
use crate::ast::ast::pipe::Pipe;
use crate::ast::ast::throw::Throw;
use crate::ast::ast::tuple::Tuple;
use crate::ast::ast::unary::UnaryPostfix;
use crate::ast::ast::unary::UnaryPrefix;
use crate::ast::ast::variable::Variable;
use crate::ast::ast::r#yield::Yield;
use crate::ast::node::NodeKind;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Parenthesized<'arena> {
    pub left_parenthesis: Span,
    pub expression: &'arena Expression<'arena>,
    pub right_parenthesis: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum Expression<'arena> {
    Binary(Binary<'arena>),
    UnaryPrefix(UnaryPrefix<'arena>),
    UnaryPostfix(UnaryPostfix<'arena>),
    Parenthesized(Parenthesized<'arena>),
    Tuple(Tuple<'arena>),
    Literal(Literal<'arena>),
    Assignment(Assignment<'arena>),
    Conditional(Conditional<'arena>),
    Vec(VecArray<'arena>),
    Dict(DictArray<'arena>),
    ArrayAccess(ArrayAccess<'arena>),
    ArrayAppend(ArrayAppend<'arena>),
    Closure(Closure<'arena>),
    ArrowFunction(ArrowFunction<'arena>),
    Async(Async<'arena>),
    Await(Await<'arena>),
    Concurrently(Concurrently<'arena>),
    Variable(Variable<'arena>),
    ConstantAccess(ConstantAccess<'arena>),
    Identifier(Identifier<'arena>),
    Match(Match<'arena>),
    Yield(Yield<'arena>),
    Throw(Throw<'arena>),
    Call(Call<'arena>),
    Access(Access<'arena>),
    ClosureCreation(ClosureCreation<'arena>),
    Parent(Keyword<'arena>),
    Static(Keyword<'arena>),
    Self_(Keyword<'arena>),
    Instantiation(Instantiation<'arena>),
    Pipe(Pipe<'arena>),
}

impl<'arena> Expression<'arena> {
    pub fn is_constant(&self) -> bool {
        match &self {
            Self::Binary(operation) => {
                operation.operator.is_constant()
                    && operation.lhs.is_constant()
                    && operation.rhs.is_constant()
            }
            Self::UnaryPrefix(operation) => {
                operation.operator.is_constant() && operation.operand.is_constant()
            }
            Self::UnaryPostfix(operation) => {
                operation.operator.is_constant() && operation.operand.is_constant()
            }
            Self::Literal(_) => true,
            Self::Identifier(_) => true,
            Self::ConstantAccess(_) => true,
            Self::Self_(_) => true,
            Self::Parent(_) => true,
            Self::Static(_) => false,
            Self::Parenthesized(expression) => expression.expression.is_constant(),
            Self::Tuple(tuple) => tuple.elements.iter().all(|element| element.is_constant()),
            Self::Access(access) => match access {
                Access::ClassConstant(ClassConstantAccess { class, .. }) => {
                    // constant is always a LocalIdentifier now
                    class.is_constant()
                }
                Access::Property(PropertyAccess { object, .. }) => {
                    // property is always a LocalIdentifier now
                    object.is_constant()
                }
                Access::NullSafeProperty(NullSafePropertyAccess { object, .. }) => {
                    // property is always a LocalIdentifier now
                    object.is_constant()
                }
                _ => false,
            },
            Self::ArrayAccess(access) => access.array.is_constant() && access.index.is_constant(),
            Self::Instantiation(instantiation) => {
                instantiation.class.is_constant()
                    && instantiation
                        .argument_list
                        .as_ref()
                        .map(|arguments| {
                            arguments.arguments.iter().all(|argument| match &argument {
                                Argument::Positional(positional_argument) => {
                                    positional_argument.ellipsis.is_none()
                                        && positional_argument.value.is_constant()
                                }
                                Argument::Named(named_argument) => {
                                    named_argument.value.is_constant()
                                }
                            })
                        })
                        .unwrap_or(true)
            }
            Self::Conditional(conditional) => {
                conditional.condition.is_constant()
                    && conditional
                        .then
                        .as_ref()
                        .map(|e| e.is_constant())
                        .unwrap_or(true)
                    && conditional.r#else.is_constant()
            }
            Self::Closure(closure) => closure.r#static.is_some(),
            Self::ClosureCreation(closure_creation) => match closure_creation {
                ClosureCreation::Function(function_closure_creation) => {
                    function_closure_creation.function.is_constant()
                }
                ClosureCreation::Method(method_closure_creation) => {
                    // method is always a LocalIdentifier now
                    method_closure_creation.object.is_constant()
                }
                ClosureCreation::StaticMethod(static_method_closure_creation) => {
                    // method is always a LocalIdentifier now
                    static_method_closure_creation.class.is_constant()
                }
            },
            _ => false,
        }
    }

    #[inline]
    pub const fn unparenthesized(&self) -> &Expression<'arena> {
        if let Expression::Parenthesized(expression) = self {
            expression.expression
        } else {
            self
        }
    }

    #[inline]
    pub const fn is_assignment(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_assignment()
        } else {
            matches!(&self, Expression::Assignment(_))
        }
    }

    #[inline]
    pub const fn is_call(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_call()
        } else {
            matches!(&self, Expression::Call(_))
        }
    }

    #[inline]
    pub const fn is_variable(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_variable()
        } else {
            matches!(&self, Expression::Variable(_))
        }
    }

    #[inline]
    pub const fn is_binary(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_binary()
        } else {
            matches!(&self, Expression::Binary(_))
        }
    }

    #[inline]
    pub const fn is_unary(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_unary()
        } else {
            matches!(
                &self,
                Expression::UnaryPrefix(_) | Expression::UnaryPostfix(_)
            )
        }
    }

    #[inline]
    pub const fn is_conditional(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_conditional()
        } else {
            matches!(&self, Expression::Conditional(_))
        }
    }

    #[inline]
    pub const fn is_unary_or_binary_or_conditional(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_unary_or_binary_or_conditional()
        } else {
            matches!(
                &self,
                Expression::UnaryPrefix(_)
                    | Expression::UnaryPostfix(_)
                    | Expression::Binary(_)
                    | Expression::Conditional(_)
            )
        }
    }

    #[inline]
    pub const fn is_true(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_true()
        } else {
            matches!(&self, Expression::Literal(Literal::True(_)))
        }
    }

    #[inline]
    pub const fn is_false(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_false()
        } else {
            matches!(&self, Expression::Literal(Literal::False(_)))
        }
    }

    #[inline]
    pub const fn evaluates_to_boolean(&self) -> bool {
        match self {
            Expression::Parenthesized(expression) => expression.expression.evaluates_to_boolean(),
            Expression::Literal(Literal::True(_)) | Expression::Literal(Literal::False(_)) => true,
            Expression::Binary(Binary { operator, .. })
                if operator.is_comparison()
                    || operator.is_logical()
                    || operator.is_instanceof() =>
            {
                true
            }
            _ => false,
        }
    }

    #[inline]
    pub fn is_literal(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_literal()
        } else {
            matches!(&self, Expression::Literal(_))
        }
    }

    #[inline]
    pub fn is_string_literal(&self) -> bool {
        if let Expression::Parenthesized(expression) = self {
            expression.expression.is_string_literal()
        } else {
            matches!(&self, Expression::Literal(Literal::String(_)))
        }
    }

    #[inline]
    pub const fn node_kind(&self) -> NodeKind {
        match &self {
            Expression::Binary(_) => NodeKind::Binary,
            Expression::ConstantAccess(_) => NodeKind::ConstantAccess,
            Expression::UnaryPrefix(_) => NodeKind::UnaryPrefix,
            Expression::UnaryPostfix(_) => NodeKind::UnaryPostfix,
            Expression::Parenthesized(_) => NodeKind::Parenthesized,
            Expression::Tuple(_) => NodeKind::Tuple,
            Expression::Literal(_) => NodeKind::Literal,
            Expression::Assignment(_) => NodeKind::Assignment,
            Expression::Conditional(_) => NodeKind::Conditional,
            Expression::Vec(_) => NodeKind::Vec,
            Expression::Dict(_) => NodeKind::Dict,
            Expression::ArrayAccess(_) => NodeKind::ArrayAccess,
            Expression::ArrayAppend(_) => NodeKind::ArrayAppend,
            Expression::Closure(_) => NodeKind::Closure,
            Expression::ArrowFunction(_) => NodeKind::ArrowFunction,
            Expression::Async(_) => NodeKind::Async,
            Expression::Await(_) => NodeKind::Await,
            Expression::Concurrently(_) => NodeKind::Concurrently,
            Expression::Variable(_) => NodeKind::Variable,
            Expression::Identifier(_) => NodeKind::Identifier,
            Expression::Match(_) => NodeKind::Match,
            Expression::Yield(_) => NodeKind::Yield,
            Expression::Throw(_) => NodeKind::Throw,
            Expression::Call(_) => NodeKind::Call,
            Expression::Access(_) => NodeKind::Access,
            Expression::ClosureCreation(_) => NodeKind::ClosureCreation,
            Expression::Instantiation(_) => NodeKind::Instantiation,
            Expression::Parent(_) => NodeKind::Keyword,
            Expression::Static(_) => NodeKind::Keyword,
            Expression::Self_(_) => NodeKind::Keyword,
            Expression::Pipe(_) => NodeKind::Pipe,
        }
    }
}

impl HasSpan for Parenthesized<'_> {
    fn span(&self) -> Span {
        self.left_parenthesis.encompass(&self.right_parenthesis)
    }
}

impl HasSpan for Expression<'_> {
    fn span(&self) -> Span {
        match &self {
            Expression::Binary(expression) => expression.span(),
            Expression::ConstantAccess(expression) => expression.span(),
            Expression::UnaryPrefix(expression) => expression.span(),
            Expression::UnaryPostfix(expression) => expression.span(),
            Expression::Parenthesized(expression) => expression.span(),
            Expression::Tuple(expression) => expression.span(),
            Expression::Literal(expression) => expression.span(),
            Expression::Assignment(expression) => expression.span(),
            Expression::Conditional(expression) => expression.span(),
            Expression::Vec(expression) => expression.span(),
            Expression::Dict(expression) => expression.span(),
            Expression::ArrayAccess(expression) => expression.span(),
            Expression::ArrayAppend(expression) => expression.span(),
            Expression::Closure(expression) => expression.span(),
            Expression::ArrowFunction(expression) => expression.span(),
            Expression::Async(expression) => expression.span(),
            Expression::Await(expression) => expression.span(),
            Expression::Concurrently(expression) => expression.span(),
            Expression::Variable(expression) => expression.span(),
            Expression::Identifier(expression) => expression.span(),
            Expression::Match(expression) => expression.span(),
            Expression::Yield(expression) => expression.span(),
            Expression::Throw(expression) => expression.span(),
            Expression::Call(expression) => expression.span(),
            Expression::Access(expression) => expression.span(),
            Expression::ClosureCreation(expression) => expression.span(),
            Expression::Parent(expression) => expression.span(),
            Expression::Static(expression) => expression.span(),
            Expression::Self_(expression) => expression.span(),
            Expression::Instantiation(expression) => expression.span(),
            Expression::Pipe(expression) => expression.span(),
        }
    }
}
