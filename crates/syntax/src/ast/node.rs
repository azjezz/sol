use std::fmt::Debug;

use serde::Serialize;
use strum::Display;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::Program;
use crate::ast::ast::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum NodeKind {
    Program,
    ConstantAccess,
    Access,
    ClassConstantAccess,
    NullSafePropertyAccess,
    PropertyAccess,
    StaticPropertyAccess,
    Argument,
    ArgumentList,
    NamedArgument,
    PositionalArgument,
    Array,
    ArrayAccess,
    ArrayAppend,
    KeyValueArrayElement,
    List,
    ValueArrayElement,
    VariadicArrayElement,
    Attribute,
    AttributeList,
    Block,
    Call,
    FunctionCall,
    MethodCall,
    NullSafeMethodCall,
    StaticMethodCall,
    ClassLikeConstant,
    EnumCase,
    EnumCaseBackedItem,
    EnumCaseItem,
    EnumCaseUnitItem,
    Extends,
    Implements,
    ClassLikeMember,
    Method,
    MethodAbstractBody,
    MethodBody,
    Property,
    PropertyAbstractItem,
    PropertyConcreteItem,
    PropertyItem,
    Class,
    Enum,
    EnumBackingTypeHint,
    Interface,
    ClosureCreation,
    FunctionClosureCreation,
    MethodClosureCreation,
    StaticMethodClosureCreation,
    Constant,
    DieConstruct,
    EmptyConstruct,
    EvalConstruct,
    ExitConstruct,
    IncludeConstruct,
    IncludeOnceConstruct,
    IssetConstruct,
    PrintConstruct,
    RequireConstruct,
    RequireOnceConstruct,
    If,
    IfBody,
    IfElseClause,
    Match,
    MatchArm,
    MatchDefaultArm,
    MatchExpressionArm,
    Expression,
    Vec,
    Dict,
    Binary,
    BinaryOperator,
    UnaryPrefix,
    UnaryPrefixOperator,
    UnaryPostfix,
    UnaryPostfixOperator,
    Parenthesized,
    Tuple,
    ArrowFunction,
    Async,
    Await,
    Closure,
    ClosureUseClause,
    Concurrently,
    ClosureUseClauseVariable,
    Function,
    FunctionLikeParameter,
    FunctionLikeParameterDefaultValue,
    FunctionLikeParameterList,
    FunctionLikeReturnTypeHint,
    FullyQualifiedIdentifier,
    Identifier,
    LocalIdentifier,
    QualifiedIdentifier,
    Instantiation,
    Keyword,
    Literal,
    Pipe,
    LiteralFloat,
    LiteralInteger,
    LiteralString,
    MagicConstant,
    Modifier,
    Namespace,
    NamespaceBody,
    NamespaceImplicitBody,
    Assignment,
    AssignmentOperator,
    Conditional,
    DoWhile,
    Foreach,
    ForeachBody,
    ForeachColonDelimitedBody,
    ForeachKeyValueTarget,
    ForeachTarget,
    ForeachValueTarget,
    For,
    ForBody,
    ForColonDelimitedBody,
    While,
    WhileBody,
    WhileColonDelimitedBody,
    Break,
    Continue,
    Return,
    Defer,
    Spawn,
    Try,
    TryCatchClause,
    TryFinallyClause,
    MaybeTypedUseItem,
    MixedUseItemList,
    TypedUseItemList,
    TypedUseItemSequence,
    Use,
    UseItem,
    UseItemAlias,
    UseItemSequence,
    UseItems,
    UseType,
    Yield,
    YieldFrom,
    YieldPair,
    YieldValue,
    Statement,
    ExpressionStatement,
    Throw,
    TypeHint,
    FunctionTypeParameter,
    TurbofishTypeArguments,
    TypeParameterList,
    TypeParameter,
    TypeParameterVariance,
    TypeParameterConstraint,
    GenericIdentifier,
    TypeArgumentList,
    WhereClause,
    WhereConstraint,
    Variable,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum Node<'ast, 'arena> {
    Program(&'ast Program<'arena>),
    Access(&'ast Access<'arena>),
    ConstantAccess(&'ast ConstantAccess<'arena>),
    ClassConstantAccess(&'ast ClassConstantAccess<'arena>),
    NullSafePropertyAccess(&'ast NullSafePropertyAccess<'arena>),
    PropertyAccess(&'ast PropertyAccess<'arena>),
    StaticPropertyAccess(&'ast StaticPropertyAccess<'arena>),
    Argument(&'ast Argument<'arena>),
    ArgumentList(&'ast ArgumentList<'arena>),
    NamedArgument(&'ast NamedArgument<'arena>),
    PositionalArgument(&'ast PositionalArgument<'arena>),
    ArrayAccess(&'ast ArrayAccess<'arena>),
    ArrayAppend(&'ast ArrayAppend<'arena>),
    KeyValueArrayElement(&'ast KeyValueArrayElement<'arena>),
    ValueArrayElement(&'ast ValueArrayElement<'arena>),
    VariadicArrayElement(&'ast VariadicArrayElement<'arena>),
    Attribute(&'ast Attribute<'arena>),
    AttributeList(&'ast AttributeList<'arena>),
    Block(&'ast Block<'arena>),
    Call(&'ast Call<'arena>),
    FunctionCall(&'ast FunctionCall<'arena>),
    MethodCall(&'ast MethodCall<'arena>),
    NullSafeMethodCall(&'ast NullSafeMethodCall<'arena>),
    StaticMethodCall(&'ast StaticMethodCall<'arena>),
    ClassLikeConstant(&'ast ClassLikeConstant<'arena>),
    EnumCase(&'ast EnumCase<'arena>),
    EnumCaseBackedItem(&'ast EnumCaseBackedItem<'arena>),
    EnumCaseItem(&'ast EnumCaseItem<'arena>),
    EnumCaseUnitItem(&'ast EnumCaseUnitItem<'arena>),
    Extends(&'ast Extends<'arena>),
    Implements(&'ast Implements<'arena>),
    ClassLikeMember(&'ast ClassLikeMember<'arena>),
    Method(&'ast Method<'arena>),
    MethodAbstractBody(&'ast MethodAbstractBody),
    MethodBody(&'ast MethodBody<'arena>),
    Property(&'ast Property<'arena>),
    PropertyAbstractItem(&'ast PropertyAbstractItem<'arena>),
    PropertyConcreteItem(&'ast PropertyConcreteItem<'arena>),
    PropertyItem(&'ast PropertyItem<'arena>),
    Class(&'ast Class<'arena>),
    Enum(&'ast Enum<'arena>),
    EnumBackingTypeHint(&'ast EnumBackingTypeHint<'arena>),
    Interface(&'ast Interface<'arena>),
    ClosureCreation(&'ast ClosureCreation<'arena>),
    FunctionClosureCreation(&'ast FunctionClosureCreation<'arena>),
    MethodClosureCreation(&'ast MethodClosureCreation<'arena>),
    StaticMethodClosureCreation(&'ast StaticMethodClosureCreation<'arena>),
    Constant(&'ast Constant<'arena>),
    If(&'ast If<'arena>),
    IfBody(&'ast IfBody<'arena>),
    IfElseClause(&'ast IfElseClause<'arena>),
    Match(&'ast Match<'arena>),
    MatchArm(&'ast MatchArm<'arena>),
    MatchDefaultArm(&'ast MatchDefaultArm<'arena>),
    MatchExpressionArm(&'ast MatchExpressionArm<'arena>),
    Expression(&'ast Expression<'arena>),
    Binary(&'ast Binary<'arena>),
    BinaryOperator(&'ast BinaryOperator<'arena>),
    UnaryPrefix(&'ast UnaryPrefix<'arena>),
    UnaryPrefixOperator(&'ast UnaryPrefixOperator),
    UnaryPostfix(&'ast UnaryPostfix<'arena>),
    UnaryPostfixOperator(&'ast UnaryPostfixOperator),
    Parenthesized(&'ast Parenthesized<'arena>),
    Tuple(&'ast Tuple<'arena>),
    ArrowFunction(&'ast ArrowFunction<'arena>),
    Async(&'ast Async<'arena>),
    Await(&'ast Await<'arena>),
    Closure(&'ast Closure<'arena>),
    ClosureUseClause(&'ast ClosureUseClause<'arena>),
    Concurrently(&'ast Concurrently<'arena>),
    ClosureUseClauseVariable(&'ast ClosureUseClauseVariable<'arena>),
    Function(&'ast Function<'arena>),
    FunctionLikeParameter(&'ast FunctionLikeParameter<'arena>),
    FunctionLikeParameterDefaultValue(&'ast FunctionLikeParameterDefaultValue<'arena>),
    FunctionLikeParameterList(&'ast FunctionLikeParameterList<'arena>),
    FunctionLikeReturnTypeHint(&'ast FunctionLikeReturnTypeHint<'arena>),
    FullyQualifiedIdentifier(&'ast FullyQualifiedIdentifier<'arena>),
    Identifier(&'ast Identifier<'arena>),
    LocalIdentifier(&'ast LocalIdentifier<'arena>),
    QualifiedIdentifier(&'ast QualifiedIdentifier<'arena>),
    Instantiation(&'ast Instantiation<'arena>),
    Keyword(&'ast Keyword<'arena>),
    Literal(&'ast Literal<'arena>),
    LiteralFloat(&'ast LiteralFloat<'arena>),
    LiteralInteger(&'ast LiteralInteger<'arena>),
    LiteralString(&'ast LiteralString<'arena>),
    Modifier(&'ast Modifier<'arena>),
    Namespace(&'ast Namespace<'arena>),
    NamespaceBody(&'ast NamespaceBody<'arena>),
    NamespaceImplicitBody(&'ast NamespaceImplicitBody<'arena>),
    Assignment(&'ast Assignment<'arena>),
    AssignmentOperator(&'ast AssignmentOperator),
    Conditional(&'ast Conditional<'arena>),
    DoWhile(&'ast DoWhile<'arena>),
    Foreach(&'ast Foreach<'arena>),
    ForeachKeyValueTarget(&'ast ForeachKeyValueTarget<'arena>),
    ForeachTarget(&'ast ForeachTarget<'arena>),
    ForeachValueTarget(&'ast ForeachValueTarget<'arena>),
    For(&'ast For<'arena>),
    While(&'ast While<'arena>),
    Break(&'ast Break<'arena>),
    Continue(&'ast Continue<'arena>),
    Return(&'ast Return<'arena>),
    Defer(&'ast Defer<'arena>),
    Spawn(&'ast Spawn<'arena>),
    Try(&'ast Try<'arena>),
    TryCatchClause(&'ast TryCatchClause<'arena>),
    TryFinallyClause(&'ast TryFinallyClause<'arena>),
    MaybeTypedUseItem(&'ast MaybeTypedUseItem<'arena>),
    MixedUseItemList(&'ast MixedUseItemList<'arena>),
    TypedUseItemList(&'ast TypedUseItemList<'arena>),
    TypedUseItemSequence(&'ast TypedUseItemSequence<'arena>),
    Use(&'ast Use<'arena>),
    UseItem(&'ast UseItem<'arena>),
    UseItemAlias(&'ast UseItemAlias<'arena>),
    UseItemSequence(&'ast UseItemSequence<'arena>),
    UseItems(&'ast UseItems<'arena>),
    UseType(&'ast UseType<'arena>),
    Yield(&'ast Yield<'arena>),
    YieldFrom(&'ast YieldFrom<'arena>),
    YieldPair(&'ast YieldPair<'arena>),
    YieldValue(&'ast YieldValue<'arena>),
    Statement(&'ast Statement<'arena>),
    ExpressionStatement(&'ast ExpressionStatement<'arena>),
    Throw(&'ast Throw<'arena>),
    TypeHint(&'ast TypeHint<'arena>),
    FunctionTypeParameter(&'ast FunctionTypeParameter<'arena>),
    TurbofishTypeArguments(&'ast TurbofishTypeArguments<'arena>),
    TypeParameterList(&'ast TypeParameterList<'arena>),
    TypeParameter(&'ast TypeParameter<'arena>),
    TypeParameterVariance(&'ast TypeParameterVariance),
    TypeParameterConstraint(&'ast TypeParameterConstraint<'arena>),
    GenericIdentifier(&'ast GenericIdentifier<'arena>),
    TypeArgumentList(&'ast TypeArgumentList<'arena>),
    WhereClause(&'ast WhereClause<'arena>),
    WhereConstraint(&'ast WhereConstraint<'arena>),
    Variable(&'ast Variable<'arena>),
    Pipe(&'ast Pipe<'arena>),
}

impl<'ast, 'arena> Node<'ast, 'arena> {
    #[inline]
    pub fn filter_map<F, T: 'ast>(&self, f: F) -> Vec<T>
    where
        F: Fn(&Node<'ast, 'arena>) -> Option<T>,
    {
        self.filter_map_internal(&f)
    }

    #[inline]
    fn filter_map_internal<F, T: 'ast>(&self, f: &F) -> Vec<T>
    where
        F: Fn(&Node<'ast, 'arena>) -> Option<T>,
    {
        let mut result = vec![];
        for child in self.children() {
            result.extend(child.filter_map_internal(f));
        }

        if let Some(child) = f(self) {
            result.push(child);
        }

        result
    }

    #[inline]
    pub const fn is_declaration(&self) -> bool {
        matches!(
            self,
            Self::Class(_)
                | Self::Interface(_)
                | Self::Enum(_)
                | Self::Function(_)
                | Self::Method(_)
        )
    }

    #[inline]
    pub const fn is_statement(&self) -> bool {
        matches!(
            self,
            Self::Statement(_)
                | Self::Namespace(_)
                | Self::Use(_)
                | Self::Class(_)
                | Self::Interface(_)
                | Self::Enum(_)
                | Self::Block(_)
                | Self::Constant(_)
                | Self::Function(_)
                | Self::Try(_)
                | Self::Foreach(_)
                | Self::For(_)
                | Self::While(_)
                | Self::DoWhile(_)
                | Self::Continue(_)
                | Self::Break(_)
                | Self::If(_)
                | Self::Return(_)
                | Self::ExpressionStatement(_)
        )
    }

    #[inline]
    pub const fn kind(&self) -> NodeKind {
        match &self {
            Self::Program(_) => NodeKind::Program,
            Self::Access(_) => NodeKind::Access,
            Self::ConstantAccess(_) => NodeKind::ConstantAccess,
            Self::ClassConstantAccess(_) => NodeKind::ClassConstantAccess,
            Self::NullSafePropertyAccess(_) => NodeKind::NullSafePropertyAccess,
            Self::PropertyAccess(_) => NodeKind::PropertyAccess,
            Self::StaticPropertyAccess(_) => NodeKind::StaticPropertyAccess,
            Self::Argument(_) => NodeKind::Argument,
            Self::ArgumentList(_) => NodeKind::ArgumentList,
            Self::NamedArgument(_) => NodeKind::NamedArgument,
            Self::PositionalArgument(_) => NodeKind::PositionalArgument,
            Self::ArrayAccess(_) => NodeKind::ArrayAccess,
            Self::ArrayAppend(_) => NodeKind::ArrayAppend,
            Self::KeyValueArrayElement(_) => NodeKind::KeyValueArrayElement,
            Self::ValueArrayElement(_) => NodeKind::ValueArrayElement,
            Self::VariadicArrayElement(_) => NodeKind::VariadicArrayElement,
            Self::Attribute(_) => NodeKind::Attribute,
            Self::AttributeList(_) => NodeKind::AttributeList,
            Self::Block(_) => NodeKind::Block,
            Self::Call(_) => NodeKind::Call,
            Self::FunctionCall(_) => NodeKind::FunctionCall,
            Self::MethodCall(_) => NodeKind::MethodCall,
            Self::NullSafeMethodCall(_) => NodeKind::NullSafeMethodCall,
            Self::StaticMethodCall(_) => NodeKind::StaticMethodCall,
            Self::ClassLikeConstant(_) => NodeKind::ClassLikeConstant,
            Self::EnumCase(_) => NodeKind::EnumCase,
            Self::EnumCaseBackedItem(_) => NodeKind::EnumCaseBackedItem,
            Self::EnumCaseItem(_) => NodeKind::EnumCaseItem,
            Self::EnumCaseUnitItem(_) => NodeKind::EnumCaseUnitItem,
            Self::Extends(_) => NodeKind::Extends,
            Self::Implements(_) => NodeKind::Implements,
            Self::ClassLikeMember(_) => NodeKind::ClassLikeMember,
            Self::Method(_) => NodeKind::Method,
            Self::MethodAbstractBody(_) => NodeKind::MethodAbstractBody,
            Self::MethodBody(_) => NodeKind::MethodBody,
            Self::Property(_) => NodeKind::Property,
            Self::PropertyAbstractItem(_) => NodeKind::PropertyAbstractItem,
            Self::PropertyConcreteItem(_) => NodeKind::PropertyConcreteItem,
            Self::PropertyItem(_) => NodeKind::PropertyItem,
            Self::Class(_) => NodeKind::Class,
            Self::Enum(_) => NodeKind::Enum,
            Self::EnumBackingTypeHint(_) => NodeKind::EnumBackingTypeHint,
            Self::Interface(_) => NodeKind::Interface,
            Self::ClosureCreation(_) => NodeKind::ClosureCreation,
            Self::FunctionClosureCreation(_) => NodeKind::FunctionClosureCreation,
            Self::MethodClosureCreation(_) => NodeKind::MethodClosureCreation,
            Self::StaticMethodClosureCreation(_) => NodeKind::StaticMethodClosureCreation,
            Self::Constant(_) => NodeKind::Constant,
            Self::If(_) => NodeKind::If,
            Self::IfBody(_) => NodeKind::IfBody,
            Self::IfElseClause(_) => NodeKind::IfElseClause,
            Self::Match(_) => NodeKind::Match,
            Self::MatchArm(_) => NodeKind::MatchArm,
            Self::MatchDefaultArm(_) => NodeKind::MatchDefaultArm,
            Self::MatchExpressionArm(_) => NodeKind::MatchExpressionArm,
            Self::Expression(_) => NodeKind::Expression,
            Self::Binary(_) => NodeKind::Binary,
            Self::BinaryOperator(_) => NodeKind::BinaryOperator,
            Self::UnaryPrefix(_) => NodeKind::UnaryPrefix,
            Self::UnaryPrefixOperator(_) => NodeKind::UnaryPrefixOperator,
            Self::UnaryPostfix(_) => NodeKind::UnaryPostfix,
            Self::UnaryPostfixOperator(_) => NodeKind::UnaryPostfixOperator,
            Self::Parenthesized(_) => NodeKind::Parenthesized,
            Self::Tuple(_) => NodeKind::Tuple,
            Self::ArrowFunction(_) => NodeKind::ArrowFunction,
            Self::Async(_) => NodeKind::Async,
            Self::Await(_) => NodeKind::Await,
            Self::Closure(_) => NodeKind::Closure,
            Self::ClosureUseClause(_) => NodeKind::ClosureUseClause,
            Self::Concurrently(_) => NodeKind::Concurrently,
            Self::ClosureUseClauseVariable(_) => NodeKind::ClosureUseClauseVariable,
            Self::Function(_) => NodeKind::Function,
            Self::FunctionLikeParameter(_) => NodeKind::FunctionLikeParameter,
            Self::FunctionLikeParameterDefaultValue(_) => {
                NodeKind::FunctionLikeParameterDefaultValue
            }
            Self::FunctionLikeParameterList(_) => NodeKind::FunctionLikeParameterList,
            Self::FunctionLikeReturnTypeHint(_) => NodeKind::FunctionLikeReturnTypeHint,
            Self::FullyQualifiedIdentifier(_) => NodeKind::FullyQualifiedIdentifier,
            Self::Identifier(_) => NodeKind::Identifier,
            Self::LocalIdentifier(_) => NodeKind::LocalIdentifier,
            Self::QualifiedIdentifier(_) => NodeKind::QualifiedIdentifier,
            Self::Instantiation(_) => NodeKind::Instantiation,
            Self::Keyword(_) => NodeKind::Keyword,
            Self::Literal(_) => NodeKind::Literal,
            Self::LiteralFloat(_) => NodeKind::LiteralFloat,
            Self::LiteralInteger(_) => NodeKind::LiteralInteger,
            Self::LiteralString(_) => NodeKind::LiteralString,
            Self::Modifier(_) => NodeKind::Modifier,
            Self::Namespace(_) => NodeKind::Namespace,
            Self::NamespaceBody(_) => NodeKind::NamespaceBody,
            Self::NamespaceImplicitBody(_) => NodeKind::NamespaceImplicitBody,
            Self::Assignment(_) => NodeKind::Assignment,
            Self::AssignmentOperator(_) => NodeKind::AssignmentOperator,
            Self::Conditional(_) => NodeKind::Conditional,
            Self::DoWhile(_) => NodeKind::DoWhile,
            Self::Foreach(_) => NodeKind::Foreach,
            Self::ForeachKeyValueTarget(_) => NodeKind::ForeachKeyValueTarget,
            Self::ForeachTarget(_) => NodeKind::ForeachTarget,
            Self::ForeachValueTarget(_) => NodeKind::ForeachValueTarget,
            Self::For(_) => NodeKind::For,
            Self::While(_) => NodeKind::While,
            Self::Break(_) => NodeKind::Break,
            Self::Continue(_) => NodeKind::Continue,
            Self::Return(_) => NodeKind::Return,
            Self::Defer(_) => NodeKind::Defer,
            Self::Spawn(_) => NodeKind::Spawn,
            Self::Try(_) => NodeKind::Try,
            Self::TryCatchClause(_) => NodeKind::TryCatchClause,
            Self::TryFinallyClause(_) => NodeKind::TryFinallyClause,
            Self::MaybeTypedUseItem(_) => NodeKind::MaybeTypedUseItem,
            Self::MixedUseItemList(_) => NodeKind::MixedUseItemList,
            Self::TypedUseItemList(_) => NodeKind::TypedUseItemList,
            Self::TypedUseItemSequence(_) => NodeKind::TypedUseItemSequence,
            Self::Use(_) => NodeKind::Use,
            Self::UseItem(_) => NodeKind::UseItem,
            Self::UseItemAlias(_) => NodeKind::UseItemAlias,
            Self::UseItemSequence(_) => NodeKind::UseItemSequence,
            Self::UseItems(_) => NodeKind::UseItems,
            Self::UseType(_) => NodeKind::UseType,
            Self::Yield(_) => NodeKind::Yield,
            Self::YieldFrom(_) => NodeKind::YieldFrom,
            Self::YieldPair(_) => NodeKind::YieldPair,
            Self::YieldValue(_) => NodeKind::YieldValue,
            Self::Statement(_) => NodeKind::Statement,
            Self::ExpressionStatement(_) => NodeKind::ExpressionStatement,
            Self::Throw(_) => NodeKind::Throw,
            Self::TypeHint(_) => NodeKind::TypeHint,
            Self::FunctionTypeParameter(_) => NodeKind::FunctionTypeParameter,
            Self::TurbofishTypeArguments(_) => NodeKind::TurbofishTypeArguments,
            Self::TypeParameterList(_) => NodeKind::TypeParameterList,
            Self::TypeParameter(_) => NodeKind::TypeParameter,
            Self::TypeParameterVariance(_) => NodeKind::TypeParameterVariance,
            Self::TypeParameterConstraint(_) => NodeKind::TypeParameterConstraint,
            Self::GenericIdentifier(_) => NodeKind::GenericIdentifier,
            Self::TypeArgumentList(_) => NodeKind::TypeArgumentList,
            Self::WhereClause(_) => NodeKind::WhereClause,
            Self::WhereConstraint(_) => NodeKind::WhereConstraint,
            Self::Variable(_) => NodeKind::Variable,
            Self::Pipe(_) => NodeKind::Pipe,
        }
    }

    #[inline]
    pub fn children(&self) -> Vec<Node<'ast, 'arena>> {
        match &self {
            Node::Program(node) => {
                let mut children = vec![];
                for node in node.statements.as_slice() {
                    children.push(Node::Statement(node));
                }

                children
            }
            Node::Access(node) => match &node {
                Access::Property(node) => vec![Node::PropertyAccess(node)],
                Access::NullSafeProperty(node) => vec![Node::NullSafePropertyAccess(node)],
                Access::StaticProperty(node) => vec![Node::StaticPropertyAccess(node)],
                Access::ClassConstant(node) => vec![Node::ClassConstantAccess(node)],
            },
            Node::ConstantAccess(node) => {
                vec![Node::Identifier(&node.name)]
            }
            Node::ClassConstantAccess(node) => {
                vec![
                    Node::Expression(node.class),
                    Node::LocalIdentifier(&node.constant),
                ]
            }
            Node::NullSafePropertyAccess(node) => {
                vec![
                    Node::Expression(node.object),
                    Node::LocalIdentifier(&node.property),
                ]
            }
            Node::PropertyAccess(node) => {
                vec![
                    Node::Expression(node.object),
                    Node::LocalIdentifier(&node.property),
                ]
            }
            Node::StaticPropertyAccess(node) => {
                vec![Node::Expression(node.class), Node::Variable(&node.property)]
            }
            Node::Argument(node) => match &node {
                Argument::Named(node) => vec![Node::NamedArgument(node)],
                Argument::Positional(node) => vec![Node::PositionalArgument(node)],
            },
            Node::ArgumentList(node) => {
                let mut children = vec![];
                for node in node.arguments.as_slice() {
                    children.push(Node::Argument(node));
                }

                children
            }
            Node::NamedArgument(node) => {
                vec![
                    Node::LocalIdentifier(&node.name),
                    Node::Expression(&node.value),
                ]
            }
            Node::PositionalArgument(node) => vec![Node::Expression(&node.value)],
            Node::ArrayAccess(node) => {
                vec![Node::Expression(node.array), Node::Expression(node.index)]
            }
            Node::ArrayAppend(node) => {
                vec![Node::Expression(node.array)]
            }
            Node::KeyValueArrayElement(node) => {
                vec![Node::Expression(node.key), Node::Expression(node.value)]
            }
            Node::ValueArrayElement(node) => vec![Node::Expression(node.value)],
            Node::VariadicArrayElement(node) => vec![Node::Expression(node.value)],
            Node::Attribute(node) => {
                let mut children = vec![Node::Identifier(&node.name)];
                if let Some(arguments) = &node.argument_list {
                    children.push(Node::ArgumentList(arguments));
                }

                children
            }
            Node::AttributeList(node) => {
                std::vec::Vec::from_iter(node.attributes.iter().map(Node::Attribute))
            }
            Node::Block(node) => {
                std::vec::Vec::from_iter(node.statements.iter().map(Node::Statement))
            }
            Node::Call(node) => match node {
                Call::Function(node) => vec![Node::FunctionCall(node)],
                Call::Method(node) => vec![Node::MethodCall(node)],
                Call::NullSafeMethod(node) => vec![Node::NullSafeMethodCall(node)],
                Call::StaticMethod(node) => vec![Node::StaticMethodCall(node)],
            },
            Node::FunctionCall(node) => {
                vec![
                    Node::Expression(node.function),
                    Node::ArgumentList(&node.argument_list),
                ]
            }
            Node::MethodCall(node) => {
                vec![
                    Node::Expression(node.object),
                    Node::LocalIdentifier(&node.method),
                    Node::ArgumentList(&node.argument_list),
                ]
            }
            Node::NullSafeMethodCall(node) => {
                vec![
                    Node::Expression(node.object),
                    Node::LocalIdentifier(&node.method),
                    Node::ArgumentList(&node.argument_list),
                ]
            }
            Node::StaticMethodCall(node) => {
                vec![
                    Node::Expression(node.class),
                    Node::LocalIdentifier(&node.method),
                    Node::ArgumentList(&node.argument_list),
                ]
            }
            Node::ClassLikeConstant(node) => {
                let mut children = vec![];
                for attr in node.attribute_lists.iter() {
                    children.push(Node::AttributeList(attr));
                }

                children.extend(node.modifiers.iter().map(Node::Modifier));
                children.push(Node::Keyword(&node.r#const));
                children.push(Node::TypeHint(&node.hint));
                children.push(Node::LocalIdentifier(&node.name));
                children.push(Node::Expression(&node.value));

                children
            }
            Node::EnumCase(node) => {
                let mut children = vec![];
                for attr in node.attribute_lists.iter() {
                    children.push(Node::AttributeList(attr));
                }

                children.push(Node::Keyword(&node.case));
                children.push(Node::EnumCaseItem(&node.item));

                children
            }
            Node::EnumCaseBackedItem(node) => {
                vec![
                    Node::LocalIdentifier(&node.name),
                    Node::Expression(&node.value),
                ]
            }
            Node::EnumCaseItem(node) => match &node {
                EnumCaseItem::Backed(node) => vec![Node::EnumCaseBackedItem(node)],
                EnumCaseItem::Unit(node) => vec![Node::EnumCaseUnitItem(node)],
            },
            Node::EnumCaseUnitItem(node) => vec![Node::LocalIdentifier(&node.name)],
            Node::Extends(node) => {
                let mut children = vec![];

                children.push(Node::Keyword(&node.extends));
                children.extend(node.types.iter().map(Node::Identifier));

                children
            }
            Node::Implements(node) => {
                let mut children = vec![];

                children.push(Node::Keyword(&node.implements));
                children.extend(node.types.iter().map(Node::Identifier));

                children
            }
            Node::ClassLikeMember(node) => match node {
                ClassLikeMember::Constant(node) => vec![Node::ClassLikeConstant(node)],
                ClassLikeMember::Property(node) => vec![Node::Property(node)],
                ClassLikeMember::EnumCase(node) => vec![Node::EnumCase(node)],
                ClassLikeMember::Method(node) => vec![Node::Method(node)],
            },
            Node::Method(node) => {
                let mut children: std::vec::Vec<Node> = vec![];

                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.extend(node.modifiers.iter().map(Node::Modifier));
                children.push(Node::Keyword(&node.function));
                children.push(Node::LocalIdentifier(&node.name));
                children.push(Node::FunctionLikeParameterList(&node.parameter_list));
                children.push(Node::FunctionLikeReturnTypeHint(&node.return_type_hint));
                children.push(Node::MethodBody(&node.body));

                children
            }
            Node::MethodAbstractBody(_) => vec![],
            Node::MethodBody(node) => match node {
                MethodBody::Abstract(node) => vec![Node::MethodAbstractBody(node)],
                MethodBody::Concrete(node) => vec![Node::Block(node)],
            },
            Node::Property(node) => {
                let mut children: std::vec::Vec<Node> = vec![];

                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.extend(node.modifiers.iter().map(Node::Modifier));
                children.push(Node::TypeHint(&node.hint));
                children.push(Node::PropertyItem(&node.item));

                children
            }
            Node::PropertyAbstractItem(node) => {
                vec![Node::Variable(&node.variable)]
            }
            Node::PropertyConcreteItem(node) => {
                vec![
                    Node::Variable(&node.variable),
                    Node::Expression(&node.value),
                ]
            }
            Node::PropertyItem(node) => match node {
                PropertyItem::Abstract(node) => vec![Node::PropertyAbstractItem(node)],
                PropertyItem::Concrete(node) => vec![Node::PropertyConcreteItem(node)],
            },
            Node::Class(node) => {
                let mut children = vec![];
                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.extend(node.modifiers.iter().map(Node::Modifier));
                children.push(Node::Keyword(&node.class));
                children.push(Node::LocalIdentifier(&node.name));
                children.extend(node.extends.iter().map(Node::Extends));
                children.extend(node.implements.iter().map(Node::Implements));
                children.extend(node.members.iter().map(Node::ClassLikeMember));

                children
            }
            Node::Enum(node) => {
                let mut children = vec![];
                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.push(Node::Keyword(&node.r#enum));
                children.push(Node::LocalIdentifier(&node.name));
                children.extend(node.backing_type_hint.iter().map(Node::EnumBackingTypeHint));
                children.extend(node.implements.iter().map(Node::Implements));
                children.extend(node.members.iter().map(Node::ClassLikeMember));

                children
            }
            Node::EnumBackingTypeHint(node) => {
                vec![Node::TypeHint(&node.hint)]
            }
            Node::Interface(node) => {
                let mut children = vec![];
                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.push(Node::Keyword(&node.interface));
                children.push(Node::LocalIdentifier(&node.name));
                children.extend(node.extends.iter().map(Node::Extends));
                children.extend(node.members.iter().map(Node::ClassLikeMember));

                children
            }
            Node::ClosureCreation(node) => vec![match node {
                ClosureCreation::Function(node) => Node::FunctionClosureCreation(node),
                ClosureCreation::Method(node) => Node::MethodClosureCreation(node),
                ClosureCreation::StaticMethod(node) => Node::StaticMethodClosureCreation(node),
            }],
            Node::FunctionClosureCreation(node) => vec![Node::Expression(node.function)],
            Node::MethodClosureCreation(node) => {
                vec![
                    Node::Expression(node.object),
                    Node::LocalIdentifier(&node.method),
                ]
            }
            Node::StaticMethodClosureCreation(node) => {
                vec![
                    Node::Expression(node.class),
                    Node::LocalIdentifier(&node.method),
                ]
            }
            Node::Constant(node) => {
                let mut children = vec![];
                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.push(Node::Keyword(&node.r#const));
                children.push(Node::LocalIdentifier(&node.name));
                children.push(Node::Expression(&node.value));

                children
            }
            Node::If(node) => {
                vec![
                    Node::Keyword(&node.r#if),
                    Node::Expression(node.condition),
                    Node::IfBody(&node.body),
                ]
            }
            Node::IfBody(node) => {
                let mut children = vec![Node::Statement(node.statement)];
                if let Some(else_clause) = &node.else_clause {
                    children.push(Node::IfElseClause(else_clause));
                }
                children
            }
            Node::IfElseClause(node) => {
                vec![Node::Keyword(&node.r#else), Node::Statement(node.statement)]
            }
            Node::Match(node) => {
                let mut children = vec![
                    Node::Keyword(&node.r#match),
                    Node::Expression(node.expression),
                ];
                children.extend(node.arms.iter().map(Node::MatchArm));

                children
            }
            Node::MatchArm(node) => match node {
                MatchArm::Expression(expr_arm) => vec![Node::MatchExpressionArm(expr_arm)],
                MatchArm::Default(default_arm) => vec![Node::MatchDefaultArm(default_arm)],
            },
            Node::MatchExpressionArm(node) => {
                let mut children = vec![];

                children.extend(node.conditions.iter().map(Node::Expression));
                children.push(Node::Expression(node.expression));

                children
            }
            Node::MatchDefaultArm(node) => {
                vec![
                    Node::Keyword(&node.default),
                    Node::Expression(node.expression),
                ]
            }
            Node::Parenthesized(node) => vec![Node::Expression(node.expression)],
            Node::Tuple(node) => {
                std::vec::Vec::from_iter(node.elements.iter().map(Node::Expression))
            }
            Node::Expression(node) => vec![match node {
                Expression::Binary(node) => Node::Binary(node),
                Expression::UnaryPrefix(node) => Node::UnaryPrefix(node),
                Expression::ConstantAccess(node) => Node::ConstantAccess(node),
                Expression::UnaryPostfix(node) => Node::UnaryPostfix(node),
                Expression::Parenthesized(node) => Node::Parenthesized(node),
                Expression::Tuple(node) => Node::Tuple(node),
                Expression::Literal(node) => Node::Literal(node),
                Expression::Assignment(node) => Node::Assignment(node),
                Expression::Conditional(node) => Node::Conditional(node),
                Expression::ArrayAccess(node) => Node::ArrayAccess(node),
                Expression::ArrayAppend(node) => Node::ArrayAppend(node),
                Expression::Closure(node) => Node::Closure(node),
                Expression::ArrowFunction(node) => Node::ArrowFunction(node),
                Expression::Async(node) => Node::Async(node),
                Expression::Await(node) => Node::Await(node),
                Expression::Concurrently(node) => Node::Concurrently(node),
                Expression::Variable(node) => Node::Variable(node),
                Expression::Identifier(node) => Node::Identifier(node),
                Expression::Match(node) => Node::Match(node),
                Expression::Yield(node) => Node::Yield(node),
                Expression::Throw(node) => Node::Throw(node),
                Expression::Call(node) => Node::Call(node),
                Expression::Access(node) => Node::Access(node),
                Expression::ClosureCreation(node) => Node::ClosureCreation(node),
                Expression::Parent(node) => Node::Keyword(node),
                Expression::Static(node) => Node::Keyword(node),
                Expression::Self_(node) => Node::Keyword(node),
                Expression::Instantiation(node) => Node::Instantiation(node),
                Expression::Pipe(node) => Node::Pipe(node),
                Expression::Vec(_) => todo!("Vec expression not yet implemented"),
                Expression::Dict(_) => todo!("Dict expression not yet implemented"),
            }],
            Node::Binary(node) => {
                vec![
                    Node::Expression(node.lhs),
                    Node::BinaryOperator(&node.operator),
                    Node::Expression(node.rhs),
                ]
            }
            Node::BinaryOperator(operator) => match operator {
                BinaryOperator::Addition(_) => vec![],
                BinaryOperator::Subtraction(_) => vec![],
                BinaryOperator::Multiplication(_) => vec![],
                BinaryOperator::Division(_) => vec![],
                BinaryOperator::Modulo(_) => vec![],
                BinaryOperator::Exponentiation(_) => vec![],
                BinaryOperator::BitwiseAnd(_) => vec![],
                BinaryOperator::BitwiseOr(_) => vec![],
                BinaryOperator::BitwiseXor(_) => vec![],
                BinaryOperator::LeftShift(_) => vec![],
                BinaryOperator::RightShift(_) => vec![],
                BinaryOperator::NullCoalesce(_) => vec![],
                BinaryOperator::Equal(_) => vec![],
                BinaryOperator::NotEqual(_) => vec![],
                BinaryOperator::Identical(_) => vec![],
                BinaryOperator::NotIdentical(_) => vec![],
                BinaryOperator::AngledNotEqual(_) => vec![],
                BinaryOperator::LessThan(_) => vec![],
                BinaryOperator::LessThanOrEqual(_) => vec![],
                BinaryOperator::GreaterThan(_) => vec![],
                BinaryOperator::GreaterThanOrEqual(_) => vec![],
                BinaryOperator::Spaceship(_) => vec![],
                BinaryOperator::StringConcat(_) => vec![],
                BinaryOperator::And(_) => vec![],
                BinaryOperator::Or(_) => vec![],
                BinaryOperator::Instanceof(keyword) => vec![Node::Keyword(keyword)],
                BinaryOperator::LowAnd(keyword) => vec![Node::Keyword(keyword)],
                BinaryOperator::LowOr(keyword) => vec![Node::Keyword(keyword)],
                BinaryOperator::LowXor(keyword) => vec![Node::Keyword(keyword)],
            },
            Node::UnaryPrefix(node) => {
                vec![
                    Node::UnaryPrefixOperator(&node.operator),
                    Node::Expression(node.operand),
                ]
            }
            Node::UnaryPostfix(node) => {
                vec![
                    Node::Expression(node.operand),
                    Node::UnaryPostfixOperator(&node.operator),
                ]
            }
            Node::UnaryPrefixOperator(_) | Node::UnaryPostfixOperator(_) => vec![],
            Node::ArrowFunction(node) => {
                let mut children = vec![];

                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                if let Some(r#static) = &node.r#static {
                    children.push(Node::Keyword(r#static));
                }
                children.push(Node::Keyword(&node.r#fn));
                children.push(Node::FunctionLikeParameterList(&node.parameter_list));
                children.push(Node::FunctionLikeReturnTypeHint(&node.return_type_hint));
                children.push(Node::Expression(node.expression));

                children
            }
            Node::Async(node) => {
                vec![
                    Node::Keyword(&node.r#async),
                    Node::Expression(node.expression),
                ]
            }
            Node::Await(node) => {
                vec![
                    Node::Keyword(&node.r#await),
                    Node::Expression(node.expression),
                ]
            }
            Node::Concurrently(node) => {
                std::vec::Vec::from_iter(node.expressions.iter().map(Node::Expression))
            }
            Node::Closure(node) => {
                let mut children = vec![];

                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.push(Node::Keyword(&node.function));
                children.push(Node::FunctionLikeParameterList(&node.parameter_list));
                if let Some(use_clause) = &node.use_clause {
                    children.push(Node::ClosureUseClause(use_clause));
                }
                children.push(Node::FunctionLikeReturnTypeHint(&node.return_type_hint));
                children.push(Node::Block(&node.body));

                children
            }
            Node::ClosureUseClause(node) => {
                let mut children = vec![Node::Keyword(&node.r#use)];
                children.extend(node.variables.iter().map(Node::ClosureUseClauseVariable));

                children
            }
            Node::ClosureUseClauseVariable(node) => vec![Node::Variable(&node.variable)],
            Node::Function(node) => {
                let mut children = vec![];

                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.push(Node::Keyword(&node.function));
                children.push(Node::LocalIdentifier(&node.name));
                children.push(Node::FunctionLikeParameterList(&node.parameter_list));
                children.push(Node::FunctionLikeReturnTypeHint(&node.return_type_hint));

                children.push(Node::Block(&node.body));

                children
            }
            Node::FunctionLikeParameterList(node) => {
                Vec::from_iter(node.parameters.iter().map(Node::FunctionLikeParameter))
            }
            Node::FunctionLikeParameter(node) => {
                let mut children = vec![];

                children.extend(node.attribute_lists.iter().map(Node::AttributeList));
                children.extend(node.modifiers.iter().map(Node::Modifier));
                children.push(Node::TypeHint(&node.hint));
                children.push(Node::Variable(&node.variable));
                if let Some(default_value) = &node.default_value {
                    children.push(Node::FunctionLikeParameterDefaultValue(default_value));
                }

                children
            }
            Node::FunctionLikeParameterDefaultValue(node) => vec![Node::Expression(&node.value)],
            Node::FunctionLikeReturnTypeHint(hint) => vec![Node::TypeHint(&hint.hint)],
            Node::FullyQualifiedIdentifier(_) => vec![],
            Node::Identifier(node) => vec![match node {
                Identifier::Local(node) => Node::LocalIdentifier(node),
                Identifier::Qualified(node) => Node::QualifiedIdentifier(node),
                Identifier::FullyQualified(node) => Node::FullyQualifiedIdentifier(node),
            }],
            Node::LocalIdentifier(_) => vec![],
            Node::QualifiedIdentifier(_) => vec![],
            Node::Instantiation(node) => {
                let mut children = vec![Node::Keyword(&node.new), Node::Expression(node.class)];

                if let Some(argument_list) = &node.argument_list {
                    children.push(Node::ArgumentList(argument_list));
                }

                children
            }
            Node::Keyword(_) => vec![],
            Node::Literal(node) => vec![match node {
                Literal::Float(node) => Node::LiteralFloat(node),
                Literal::Integer(node) => Node::LiteralInteger(node),
                Literal::String(node) => Node::LiteralString(node),
                Literal::True(node) => Node::Keyword(node),
                Literal::False(node) => Node::Keyword(node),
                Literal::Null(node) => Node::Keyword(node),
            }],
            Node::LiteralFloat(_) => vec![],
            Node::LiteralInteger(_) => vec![],
            Node::LiteralString(_) => vec![],
            Node::Modifier(node) => vec![match node {
                Modifier::Abstract(node) => Node::Keyword(node),
                Modifier::Final(node) => Node::Keyword(node),
                Modifier::Private(node) => Node::Keyword(node),
                Modifier::Protected(node) => Node::Keyword(node),
                Modifier::Public(node) => Node::Keyword(node),
                Modifier::Static(node) => Node::Keyword(node),
                Modifier::Readonly(node) => Node::Keyword(node),
                Modifier::PrivateSet(node) => Node::Keyword(node),
                Modifier::ProtectedSet(node) => Node::Keyword(node),
                Modifier::PublicSet(node) => Node::Keyword(node),
            }],
            Node::Namespace(node) => {
                let mut children = vec![Node::Keyword(&node.r#namespace)];

                if let Some(name) = &node.name {
                    children.push(Node::Identifier(name));
                }

                children.push(Node::NamespaceBody(&node.body));

                children
            }
            Node::NamespaceBody(node) => {
                vec![match node {
                    NamespaceBody::BraceDelimited(node) => Node::Block(node),
                    NamespaceBody::Implicit(node) => Node::NamespaceImplicitBody(node),
                }]
            }
            Node::NamespaceImplicitBody(node) => {
                std::vec::Vec::from_iter(node.statements.iter().map(Node::Statement))
            }
            Node::Assignment(node) => {
                vec![
                    Node::Expression(node.lhs),
                    Node::AssignmentOperator(&node.operator),
                    Node::Expression(node.rhs),
                ]
            }
            Node::AssignmentOperator(_) => vec![],
            Node::Conditional(node) => {
                let mut children = vec![Node::Expression(node.condition)];

                if let Some(then) = &node.then {
                    children.push(Node::Expression(then));
                }

                children.push(Node::Expression(node.r#else));

                children
            }
            Node::DoWhile(node) => vec![
                Node::Keyword(&node.r#do),
                Node::Statement(node.statement),
                Node::Keyword(&node.r#while),
                Node::Expression(node.condition),
            ],
            Node::Foreach(node) => vec![
                Node::Keyword(&node.r#foreach),
                Node::Expression(node.expression),
                Node::Keyword(&node.r#as),
                Node::ForeachTarget(&node.target),
                Node::Statement(node.body),
            ],
            Node::ForeachKeyValueTarget(node) => {
                vec![Node::Expression(node.key), Node::Expression(node.value)]
            }
            Node::ForeachTarget(node) => vec![match node {
                ForeachTarget::KeyValue(node) => Node::ForeachKeyValueTarget(node),
                ForeachTarget::Value(node) => Node::ForeachValueTarget(node),
            }],
            Node::ForeachValueTarget(node) => vec![Node::Expression(node.value)],
            Node::For(node) => {
                let mut children = vec![Node::Keyword(&node.r#for)];

                children.extend(node.initializations.iter().map(Node::Expression));
                children.extend(node.conditions.iter().map(Node::Expression));
                children.extend(node.increments.iter().map(Node::Expression));
                children.push(Node::Statement(node.body));

                children
            }
            Node::While(node) => {
                vec![
                    Node::Keyword(&node.r#while),
                    Node::Expression(node.condition),
                    Node::Statement(node.body),
                ]
            }
            Node::Break(node) => {
                let mut children = vec![Node::Keyword(&node.r#break)];

                if let Some(level) = &node.level {
                    children.push(Node::Expression(level));
                }

                children
            }
            Node::Continue(node) => {
                let mut children = vec![Node::Keyword(&node.r#continue)];

                if let Some(level) = &node.level {
                    children.push(Node::Expression(level));
                }

                children
            }
            Node::Return(node) => {
                let mut children = vec![Node::Keyword(&node.r#return)];

                if let Some(value) = &node.value {
                    children.push(Node::Expression(value));
                }

                children
            }
            Node::Defer(node) => {
                vec![
                    Node::Keyword(&node.defer),
                    Node::Expression(node.expression),
                ]
            }
            Node::Spawn(node) => {
                vec![Node::Keyword(&node.spawn), Node::Block(&node.block)]
            }
            Node::Try(node) => {
                let mut children = vec![];

                children.push(Node::Keyword(&node.r#try));
                children.push(Node::Block(&node.block));
                children.extend(node.catch_clauses.iter().map(Node::TryCatchClause));
                if let Some(finally) = &node.finally_clause {
                    children.push(Node::TryFinallyClause(finally));
                }

                children
            }
            Node::TryCatchClause(node) => {
                let mut children = vec![Node::Keyword(&node.r#catch), Node::TypeHint(&node.hint)];
                if let Some(variable) = &node.variable {
                    children.push(Node::Variable(variable));
                }
                children.push(Node::Block(&node.block));

                children
            }
            Node::TryFinallyClause(node) => {
                vec![Node::Keyword(&node.r#finally), Node::Block(&node.block)]
            }
            Node::MaybeTypedUseItem(node) => {
                let mut children = vec![];
                if let Some(r#type) = &node.r#type {
                    children.push(Node::UseType(r#type));
                }

                children.push(Node::UseItem(&node.item));

                children
            }
            Node::MixedUseItemList(node) => {
                let mut children = vec![Node::Identifier(&node.namespace)];

                children.extend(node.items.iter().map(Node::MaybeTypedUseItem));

                children
            }
            Node::TypedUseItemList(node) => {
                let mut children = vec![
                    Node::UseType(&node.r#type),
                    Node::Identifier(&node.namespace),
                ];

                children.extend(node.items.iter().map(Node::UseItem));

                children
            }
            Node::TypedUseItemSequence(node) => {
                let mut children = vec![Node::UseType(&node.r#type)];

                children.extend(node.items.iter().map(Node::UseItem));
                children
            }
            Node::Use(node) => {
                vec![Node::Keyword(&node.r#use), Node::UseItems(&node.items)]
            }
            Node::UseItem(node) => {
                let mut result = vec![Node::Identifier(&node.name)];

                if let Some(alias) = &node.alias {
                    result.push(Node::UseItemAlias(alias));
                }

                result
            }
            Node::UseItemAlias(node) => {
                vec![
                    Node::Keyword(&node.r#as),
                    Node::LocalIdentifier(&node.identifier),
                ]
            }
            Node::UseItemSequence(node) => {
                let mut children = vec![];
                for item in node.items.iter() {
                    children.push(Node::UseItem(item));
                }

                children
            }
            Node::UseItems(node) => vec![match node {
                UseItems::Sequence(node) => Node::UseItemSequence(node),
                UseItems::TypedList(node) => Node::TypedUseItemList(node),
                UseItems::MixedList(node) => Node::MixedUseItemList(node),
                UseItems::TypedSequence(node) => Node::TypedUseItemSequence(node),
            }],
            Node::UseType(node) => vec![match node {
                UseType::Const(node) => Node::Keyword(node),
                UseType::Function(node) => Node::Keyword(node),
            }],
            Node::Yield(node) => vec![match node {
                Yield::Value(node) => Node::YieldValue(node),
                Yield::Pair(node) => Node::YieldPair(node),
                Yield::From(node) => Node::YieldFrom(node),
            }],
            Node::YieldFrom(node) => {
                vec![
                    Node::Keyword(&node.r#yield),
                    Node::Keyword(&node.from),
                    Node::Expression(node.iterator),
                ]
            }
            Node::YieldPair(node) => {
                vec![
                    Node::Keyword(&node.r#yield),
                    Node::Expression(node.key),
                    Node::Expression(node.value),
                ]
            }
            Node::YieldValue(node) => match &node.value {
                Some(value) => vec![Node::Keyword(&node.r#yield), Node::Expression(value)],
                None => vec![Node::Keyword(&node.r#yield)],
            },
            Node::Statement(node) => match node {
                Statement::Namespace(node) => vec![Node::Namespace(node)],
                Statement::Use(node) => vec![Node::Use(node)],
                Statement::Class(node) => vec![Node::Class(node)],
                Statement::Interface(node) => vec![Node::Interface(node)],
                Statement::Enum(node) => vec![Node::Enum(node)],
                Statement::Block(node) => vec![Node::Block(node)],
                Statement::Constant(node) => vec![Node::Constant(node)],
                Statement::Function(node) => vec![Node::Function(node)],
                Statement::Try(node) => vec![Node::Try(node)],
                Statement::Foreach(node) => vec![Node::Foreach(node)],
                Statement::For(node) => vec![Node::For(node)],
                Statement::While(node) => vec![Node::While(node)],
                Statement::DoWhile(node) => vec![Node::DoWhile(node)],
                Statement::Continue(node) => vec![Node::Continue(node)],
                Statement::Break(node) => vec![Node::Break(node)],
                Statement::If(node) => vec![Node::If(node)],
                Statement::Return(node) => vec![Node::Return(node)],
                Statement::Defer(node) => vec![Node::Defer(node)],
                Statement::Spawn(node) => vec![Node::Spawn(node)],
                Statement::Expression(node) => vec![Node::ExpressionStatement(node)],
                Statement::Noop(_) => vec![],
            },
            Node::ExpressionStatement(node) => {
                vec![Node::Expression(node.expression)]
            }
            Node::Throw(node) => vec![Node::Keyword(&node.throw), Node::Expression(node.exception)],
            Node::TypeHint(node) => match &node {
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
                | TypeHint::Self_(keyword) => vec![Node::Keyword(keyword)],
                TypeHint::Vec(keyword, type_arguments)
                | TypeHint::Dict(keyword, type_arguments) => {
                    vec![
                        Node::Keyword(keyword),
                        Node::TypeArgumentList(type_arguments),
                    ]
                }
                TypeHint::Identifier(generic_id) => vec![Node::GenericIdentifier(generic_id)],
                TypeHint::Union(hints) | TypeHint::Intersection(hints) => {
                    hints.iter().map(Node::TypeHint).collect()
                }
                TypeHint::Tuple { hints, .. } => hints.iter().map(Node::TypeHint).collect(),
                TypeHint::Function {
                    parameters,
                    return_type,
                    r#fn,
                    ..
                } => {
                    let mut children = vec![Node::Keyword(r#fn)];
                    children.extend(parameters.iter().map(Node::FunctionTypeParameter));
                    children.push(Node::TypeHint(return_type));
                    children
                }
                TypeHint::Parenthesized { hint, .. } => vec![Node::TypeHint(hint)],
            },
            Node::FunctionTypeParameter(node) => vec![Node::TypeHint(&node.hint)],
            Node::TurbofishTypeArguments(node) => node.hints.iter().map(Node::TypeHint).collect(),
            Node::TypeParameterList(node) => {
                node.parameters.iter().map(Node::TypeParameter).collect()
            }
            Node::TypeParameter(node) => {
                let mut children = vec![];
                if let Some(variance) = &node.variance {
                    children.push(Node::TypeParameterVariance(variance));
                }
                children.push(Node::LocalIdentifier(&node.name));
                if let Some(constraint) = &node.constraint {
                    children.push(Node::TypeParameterConstraint(constraint));
                }
                children
            }
            Node::TypeParameterVariance(_) => vec![],
            Node::TypeParameterConstraint(node) => {
                vec![Node::Keyword(&node.r#as), Node::TypeHint(&node.hint)]
            }
            Node::GenericIdentifier(node) => {
                let mut children = vec![Node::Identifier(&node.identifier)];
                if let Some(type_arguments) = &node.type_arguments {
                    children.push(Node::TypeArgumentList(type_arguments));
                }
                children
            }
            Node::TypeArgumentList(node) => node.hints.iter().map(Node::TypeHint).collect(),
            Node::WhereClause(node) => {
                let mut children = vec![Node::Keyword(&node.r#where)];
                children.extend(node.constraints.iter().map(Node::WhereConstraint));
                children
            }
            Node::WhereConstraint(node) => {
                vec![
                    Node::LocalIdentifier(&node.parameter),
                    Node::Keyword(&node.r#is),
                    Node::TypeHint(&node.hint),
                ]
            }
            Node::Variable(_) => vec![],
            Node::Pipe(pipe) => {
                vec![
                    Node::Expression(pipe.input),
                    Node::Expression(pipe.callable),
                ]
            }
        }
    }
}

impl HasSpan for Node<'_, '_> {
    fn span(&self) -> Span {
        match self {
            Self::Program(node) => node.span(),
            Self::Access(node) => node.span(),
            Self::ConstantAccess(node) => node.span(),
            Self::ClassConstantAccess(node) => node.span(),
            Self::NullSafePropertyAccess(node) => node.span(),
            Self::PropertyAccess(node) => node.span(),
            Self::StaticPropertyAccess(node) => node.span(),
            Self::Argument(node) => node.span(),
            Self::ArgumentList(node) => node.span(),
            Self::NamedArgument(node) => node.span(),
            Self::PositionalArgument(node) => node.span(),
            Self::ArrayAccess(node) => node.span(),
            Self::ArrayAppend(node) => node.span(),
            Self::KeyValueArrayElement(node) => node.span(),
            Self::ValueArrayElement(node) => node.span(),
            Self::VariadicArrayElement(node) => node.span(),
            Self::Attribute(node) => node.span(),
            Self::AttributeList(node) => node.span(),
            Self::Block(node) => node.span(),
            Self::Call(node) => node.span(),
            Self::FunctionCall(node) => node.span(),
            Self::MethodCall(node) => node.span(),
            Self::NullSafeMethodCall(node) => node.span(),
            Self::StaticMethodCall(node) => node.span(),
            Self::ClassLikeConstant(node) => node.span(),
            Self::EnumCase(node) => node.span(),
            Self::EnumCaseBackedItem(node) => node.span(),
            Self::EnumCaseItem(node) => node.span(),
            Self::EnumCaseUnitItem(node) => node.span(),
            Self::Extends(node) => node.span(),
            Self::Implements(node) => node.span(),
            Self::ClassLikeMember(node) => node.span(),
            Self::Method(node) => node.span(),
            Self::MethodAbstractBody(node) => node.span(),
            Self::MethodBody(node) => node.span(),
            Self::Property(node) => node.span(),
            Self::PropertyAbstractItem(node) => node.span(),
            Self::PropertyConcreteItem(node) => node.span(),
            Self::PropertyItem(node) => node.span(),
            Self::Class(node) => node.span(),
            Self::Enum(node) => node.span(),
            Self::EnumBackingTypeHint(node) => node.span(),
            Self::Interface(node) => node.span(),
            Self::ClosureCreation(node) => node.span(),
            Self::FunctionClosureCreation(node) => node.span(),
            Self::MethodClosureCreation(node) => node.span(),
            Self::StaticMethodClosureCreation(node) => node.span(),
            Self::Constant(node) => node.span(),
            Self::If(node) => node.span(),
            Self::IfBody(node) => node.span(),
            Self::IfElseClause(node) => node.span(),
            Self::Match(node) => node.span(),
            Self::MatchArm(node) => node.span(),
            Self::MatchDefaultArm(node) => node.span(),
            Self::MatchExpressionArm(node) => node.span(),
            Self::Expression(node) => node.span(),
            Self::Binary(node) => node.span(),
            Self::BinaryOperator(node) => node.span(),
            Self::UnaryPrefix(node) => node.span(),
            Self::UnaryPrefixOperator(node) => node.span(),
            Self::UnaryPostfix(node) => node.span(),
            Self::UnaryPostfixOperator(node) => node.span(),
            Self::Parenthesized(node) => node.span(),
            Self::Tuple(node) => node.span(),
            Self::ArrowFunction(node) => node.span(),
            Self::Async(node) => node.span(),
            Self::Await(node) => node.span(),
            Self::Closure(node) => node.span(),
            Self::ClosureUseClause(node) => node.span(),
            Self::Concurrently(node) => node.span(),
            Self::ClosureUseClauseVariable(node) => node.span(),
            Self::Function(node) => node.span(),
            Self::FunctionLikeParameter(node) => node.span(),
            Self::FunctionLikeParameterDefaultValue(node) => node.span(),
            Self::FunctionLikeParameterList(node) => node.span(),
            Self::FunctionLikeReturnTypeHint(node) => node.span(),
            Self::FullyQualifiedIdentifier(node) => node.span(),
            Self::Identifier(node) => node.span(),
            Self::LocalIdentifier(node) => node.span(),
            Self::QualifiedIdentifier(node) => node.span(),
            Self::Instantiation(node) => node.span(),
            Self::Keyword(node) => node.span(),
            Self::Literal(node) => node.span(),
            Self::LiteralFloat(node) => node.span(),
            Self::LiteralInteger(node) => node.span(),
            Self::LiteralString(node) => node.span(),
            Self::Modifier(node) => node.span(),
            Self::Namespace(node) => node.span(),
            Self::NamespaceBody(node) => node.span(),
            Self::NamespaceImplicitBody(node) => node.span(),
            Self::Assignment(node) => node.span(),
            Self::AssignmentOperator(node) => node.span(),
            Self::Conditional(node) => node.span(),
            Self::DoWhile(node) => node.span(),
            Self::Foreach(node) => node.span(),
            Self::ForeachKeyValueTarget(node) => node.span(),
            Self::ForeachTarget(node) => node.span(),
            Self::ForeachValueTarget(node) => node.span(),
            Self::For(node) => node.span(),
            Self::While(node) => node.span(),
            Self::Break(node) => node.span(),
            Self::Continue(node) => node.span(),
            Self::Return(node) => node.span(),
            Self::Defer(node) => node.span(),
            Self::Spawn(node) => node.span(),
            Self::Try(node) => node.span(),
            Self::TryCatchClause(node) => node.span(),
            Self::TryFinallyClause(node) => node.span(),
            Self::MaybeTypedUseItem(node) => node.span(),
            Self::MixedUseItemList(node) => node.span(),
            Self::TypedUseItemList(node) => node.span(),
            Self::TypedUseItemSequence(node) => node.span(),
            Self::Use(node) => node.span(),
            Self::UseItem(node) => node.span(),
            Self::UseItemAlias(node) => node.span(),
            Self::UseItemSequence(node) => node.span(),
            Self::UseItems(node) => node.span(),
            Self::UseType(node) => node.span(),
            Self::Yield(node) => node.span(),
            Self::YieldFrom(node) => node.span(),
            Self::YieldPair(node) => node.span(),
            Self::YieldValue(node) => node.span(),
            Self::Statement(node) => node.span(),
            Self::ExpressionStatement(node) => node.span(),
            Self::Throw(node) => node.span(),
            Self::TypeHint(node) => node.span(),
            Self::FunctionTypeParameter(node) => node.span(),
            Self::TurbofishTypeArguments(node) => node.span(),
            Self::TypeParameterList(node) => node.span(),
            Self::TypeParameter(node) => node.span(),
            Self::TypeParameterVariance(node) => node.span(),
            Self::TypeParameterConstraint(node) => node.span(),
            Self::GenericIdentifier(node) => node.span(),
            Self::TypeArgumentList(node) => node.span(),
            Self::WhereClause(node) => node.span(),
            Self::WhereConstraint(node) => node.span(),
            Self::Variable(node) => node.span(),
            Self::Pipe(node) => node.span(),
        }
    }
}
