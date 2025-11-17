use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::block::Block;
use crate::ast::ast::keyword::Keyword;
use crate::ast::ast::type_hint::TypeHint;
use crate::ast::ast::variable::Variable;
use crate::ast::sequence::Sequence;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Try<'arena> {
    pub r#try: Keyword<'arena>,
    pub block: Block<'arena>,
    pub catch_clauses: Sequence<'arena, TryCatchClause<'arena>>,
    pub finally_clause: Option<TryFinallyClause<'arena>>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TryCatchClause<'arena> {
    pub r#catch: Keyword<'arena>,
    pub left_parenthesis: Span,
    pub hint: TypeHint<'arena>,
    pub variable: Option<Variable<'arena>>,
    pub right_parenthesis: Span,
    pub block: Block<'arena>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct TryFinallyClause<'arena> {
    pub r#finally: Keyword<'arena>,
    pub block: Block<'arena>,
}

impl HasSpan for Try<'_> {
    fn span(&self) -> Span {
        match &self.finally_clause {
            Some(finally) => self.r#try.span().encompass(&finally.span()),
            None => match self.catch_clauses.iter().last() {
                Some(catch_block) => self.r#try.span().encompass(&catch_block.span()),
                None => self.r#try.span().encompass(&self.block.span()),
            },
        }
    }
}

impl HasSpan for TryCatchClause<'_> {
    fn span(&self) -> Span {
        self.r#catch.span().encompass(&self.block.span())
    }
}

impl HasSpan for TryFinallyClause<'_> {
    fn span(&self) -> Span {
        self.r#finally.span().encompass(&self.block.span())
    }
}
