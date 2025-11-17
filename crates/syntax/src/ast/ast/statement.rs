use serde::Serialize;
use strum::Display;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::block::Block;
use crate::ast::ast::class_like::Class;
use crate::ast::ast::class_like::Enum;
use crate::ast::ast::class_like::Interface;
use crate::ast::ast::constant::Constant;
use crate::ast::ast::control_flow::r#if::If;
use crate::ast::ast::defer::Defer;
use crate::ast::ast::expression::Expression;
use crate::ast::ast::function_like::function::Function;
use crate::ast::ast::r#loop::Break;
use crate::ast::ast::r#loop::Continue;
use crate::ast::ast::r#loop::do_while::DoWhile;
use crate::ast::ast::r#loop::r#for::For;
use crate::ast::ast::r#loop::foreach::Foreach;
use crate::ast::ast::r#loop::r#while::While;
use crate::ast::ast::namespace::Namespace;
use crate::ast::ast::r#return::Return;
use crate::ast::ast::spawn::Spawn;
use crate::ast::ast::r#try::Try;
use crate::ast::ast::r#use::Use;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct ExpressionStatement<'arena> {
    pub expression: &'arena Expression<'arena>,
    pub semicolon: Span,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum Statement<'arena> {
    Namespace(Namespace<'arena>),
    Use(Use<'arena>),
    Class(Class<'arena>),
    Interface(Interface<'arena>),
    Enum(Enum<'arena>),
    Block(Block<'arena>),
    Constant(Constant<'arena>),
    Function(Function<'arena>),
    Try(Try<'arena>),
    Foreach(Foreach<'arena>),
    For(For<'arena>),
    While(While<'arena>),
    DoWhile(DoWhile<'arena>),
    Continue(Continue<'arena>),
    Break(Break<'arena>),
    If(If<'arena>),
    Return(Return<'arena>),
    Defer(Defer<'arena>),
    Spawn(Spawn<'arena>),
    Expression(ExpressionStatement<'arena>),
    Noop(Span),
}

impl Statement<'_> {
    #[inline]
    pub const fn is_loop(&self) -> bool {
        matches!(
            self,
            Statement::For(_) | Statement::Foreach(_) | Statement::While(_) | Statement::DoWhile(_)
        )
    }

    #[inline]
    pub const fn is_control_flow(&self) -> bool {
        matches!(
            self,
            Statement::If(_) | Statement::Try(_) | Statement::Continue(_) | Statement::Break(_)
        )
    }

    #[inline]
    pub const fn is_declaration(&self) -> bool {
        matches!(
            self,
            Statement::Namespace(_)
                | Statement::Class(_)
                | Statement::Interface(_)
                | Statement::Enum(_)
                | Statement::Constant(_)
                | Statement::Function(_)
        )
    }

    #[inline]
    pub const fn is_noop(&self) -> bool {
        matches!(self, Statement::Noop(_))
    }
}

impl HasSpan for ExpressionStatement<'_> {
    fn span(&self) -> Span {
        self.expression.span().encompass(&self.semicolon)
    }
}

impl HasSpan for Statement<'_> {
    fn span(&self) -> Span {
        match self {
            Statement::Namespace(statement) => statement.span(),
            Statement::Use(statement) => statement.span(),
            Statement::Class(statement) => statement.span(),
            Statement::Interface(statement) => statement.span(),
            Statement::Enum(statement) => statement.span(),
            Statement::Block(statement) => statement.span(),
            Statement::Constant(statement) => statement.span(),
            Statement::Function(statement) => statement.span(),
            Statement::Try(statement) => statement.span(),
            Statement::Foreach(statement) => statement.span(),
            Statement::For(statement) => statement.span(),
            Statement::While(statement) => statement.span(),
            Statement::DoWhile(statement) => statement.span(),
            Statement::Continue(statement) => statement.span(),
            Statement::Break(statement) => statement.span(),
            Statement::If(statement) => statement.span(),
            Statement::Return(statement) => statement.span(),
            Statement::Defer(statement) => statement.span(),
            Statement::Spawn(statement) => statement.span(),
            Statement::Expression(statement) => statement.span(),
            Statement::Noop(span) => *span,
        }
    }
}
