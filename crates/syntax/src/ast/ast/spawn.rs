use serde::Serialize;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::ast::block::Block;
use crate::ast::ast::keyword::Keyword;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Spawn<'arena> {
    pub spawn: Keyword<'arena>,
    pub block: Block<'arena>,
}

impl HasSpan for Spawn<'_> {
    fn span(&self) -> Span {
        self.spawn.span().encompass(&self.block.span())
    }
}
