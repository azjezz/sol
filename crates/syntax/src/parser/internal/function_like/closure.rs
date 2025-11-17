use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_closure_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<Closure<'arena>, ParseError> {
        Ok(Closure {
            attribute_lists: attributes,
            r#static: self.maybe_expect_keyword(state, T!["static"])?,
            function: self.expect_keyword(state, T!["function"])?,
            parameter_list: self.parse_function_like_parameter_list(state)?,
            use_clause: self.parse_optional_closure_use_clause(state)?,
            return_type_hint: self.parse_function_like_return_type_hint(state)?,
            body: self.parse_block(state)?,
        })
    }

    pub(crate) fn parse_optional_closure_use_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<ClosureUseClause<'arena>>, ParseError> {
        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["use"]) => Some(self.parse_closure_use_clause(state)?),
            _ => None,
        })
    }

    pub(crate) fn parse_closure_use_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<ClosureUseClause<'arena>, ParseError> {
        Ok(ClosureUseClause {
            r#use: self.expect_keyword(state, T!["use"])?,
            left_parenthesis: self.expect_span(state, T!["("])?,
            variables: {
                let mut variables = Vec::new_in(self.arena);
                let mut commas = Vec::new_in(self.arena);
                loop {
                    let token = state.cursor.peek()?;
                    if T![")"] == token.kind {
                        break;
                    }

                    variables.push(self.parse_closure_use_clause_variable(state)?);

                    match self.maybe_expect(state, T![","])? {
                        Some(comma) => {
                            commas.push(comma);
                        }
                        None => break,
                    }
                }

                TokenSeparatedSequence::new(variables, commas)
            },
            right_parenthesis: self.expect_span(state, T![")"])?,
        })
    }

    pub(crate) fn parse_closure_use_clause_variable(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<ClosureUseClauseVariable<'arena>, ParseError> {
        Ok(ClosureUseClauseVariable {
            variable: self.parse_variable(state)?,
        })
    }
}
