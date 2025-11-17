#![expect(clippy::module_inception)]

use std::fmt::Debug;

use serde::Serialize;

use sol_source::SourceId;
use sol_span::HasSpan;
use sol_span::Span;

pub use crate::ast::ast::*;
pub use crate::ast::node::*;
pub use crate::ast::sequence::Sequence;
pub use crate::ast::trivia::Trivia;
pub use crate::ast::trivia::TriviaKind;

pub mod ast;
pub mod node;
pub mod sequence;
pub mod trivia;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Program<'arena> {
    pub source_id: SourceId,
    pub source_text: &'arena str,
    pub trivia: Sequence<'arena, Trivia<'arena>>,
    pub statements: Sequence<'arena, Statement<'arena>>,
}

impl Program<'_> {
    pub fn has_script(&self) -> bool {
        !self.statements.is_empty()
    }
}

impl HasSpan for Program<'_> {
    fn span(&self) -> Span {
        let start = self
            .statements
            .first()
            .map(|stmt| stmt.span().start())
            .unwrap_or(0u32);
        let end = self
            .statements
            .last()
            .map(|stmt| stmt.span().end())
            .unwrap_or(0u32);

        Span::new(self.source_id, start, end)
    }
}
