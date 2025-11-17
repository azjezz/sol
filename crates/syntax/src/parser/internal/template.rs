use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

use bumpalo::collections::Vec;
use sol_span::Span;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_optional_type_parameter_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<TypeParameterList<'arena>>, ParseError> {
        if state.cursor.peek()?.kind != T!["<"] {
            return Ok(None);
        }

        Ok(Some(self.parse_type_parameter_list(state)?))
    }

    /// Parse a type parameter list for declarations (class Foo<T, U as Bar>)
    pub(crate) fn parse_type_parameter_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<TypeParameterList<'arena>, ParseError> {
        let left_angle = self.expect_span(state, T!["<"])?;

        let mut parameters = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);

        // Parse first parameter
        parameters.push(self.parse_type_parameter(state)?);

        // Parse remaining parameters
        while state.cursor.peek()?.kind == T![","] {
            commas.push(state.cursor.consume()?);
            parameters.push(self.parse_type_parameter(state)?);
        }

        let right_angle = {
            if let Some(token) = state.ignored_shift_at {
                // Consuming the second `>` from a previous `>>`
                state.cursor.eat(T![">>"])?;
                state.ignored_shift_at = None;
                Span::new(token.span.0, token.span.1 + 1, token.span.1 + 2)
            } else {
                let current = state.cursor.peek()?;
                if current.kind == T![">>"] {
                    // Found `>>`, split it: use first `>`, save second
                    state.ignored_shift_at = Some(current);
                    Span::new(current.span.0, current.span.1, current.span.1 + 1)
                } else {
                    // Normal single `>` token
                    self.expect_span(state, T![">"])?
                }
            }
        };

        Ok(TypeParameterList {
            left_angle,
            parameters: TokenSeparatedSequence::new(parameters, commas),
            right_angle,
        })
    }

    /// Parse a single type parameter (T, +T, T as Foo)
    fn parse_type_parameter(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<TypeParameter<'arena>, ParseError> {
        // Check for variance (+T)
        let variance = if state.cursor.peek()?.kind == T!["+"] {
            Some(TypeParameterVariance {
                plus: state.cursor.consume()?.span,
            })
        } else {
            None
        };

        // Parse parameter name
        let name = self.parse_local_identifier(state)?;

        // Check for constraint (as Type)
        let constraint = if state.cursor.peek()?.kind == T!["as"] {
            let r#as = self.expect_keyword(state, T!["as"])?;
            let hint = self.parse_type_hint(state)?;
            Some(TypeParameterConstraint { r#as, hint })
        } else {
            None
        };

        Ok(TypeParameter {
            variance,
            name,
            constraint,
        })
    }

    /// Parse an optional type argument list for usage in type hints (Foo<int, string>)
    pub(crate) fn parse_optional_type_argument_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<TypeArgumentList<'arena>>, ParseError> {
        if state.cursor.peek()?.kind != T!["<"] {
            return Ok(None);
        }

        Ok(Some(self.parse_type_argument_list(state)?))
    }

    /// Parse a type argument list for usage in type hints (Foo<int, string>)
    pub(crate) fn parse_type_argument_list(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<TypeArgumentList<'arena>, ParseError> {
        let left_angle = self.expect_span(state, T!["<"])?;

        let mut hints = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);

        // Parse first type
        hints.push(self.parse_type_hint(state)?);

        // Parse remaining types
        while state.cursor.peek()?.kind == T![","] {
            commas.push(state.cursor.consume()?);
            hints.push(self.parse_type_hint(state)?);
        }

        let right_angle = {
            if let Some(token) = state.ignored_shift_at {
                // Consuming the second `>` from a previous `>>`
                state.cursor.eat(T![">>"])?;
                state.ignored_shift_at = None;
                Span::new(token.span.0, token.span.1 + 1, token.span.1 + 2)
            } else {
                let current = state.cursor.peek()?;
                if current.kind == T![">>"] {
                    // Found `>>`, split it: use first `>`, save second
                    state.ignored_shift_at = Some(current);
                    Span::new(current.span.0, current.span.1, current.span.1 + 1)
                } else {
                    // Normal single `>` token
                    self.expect_span(state, T![">"])?
                }
            }
        };

        Ok(TypeArgumentList {
            left_angle,
            hints: TokenSeparatedSequence::new(hints, commas),
            right_angle,
        })
    }

    /// Parse an optional where clause (where T is num, U is string)
    pub(crate) fn parse_optional_where_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<WhereClause<'arena>>, ParseError> {
        if state.cursor.peek()?.kind != T!["where"] {
            return Ok(None);
        }

        Ok(Some(self.parse_where_clause(state)?))
    }

    /// Parse a where clause (where T is num, U is string)
    pub(crate) fn parse_where_clause(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<WhereClause<'arena>, ParseError> {
        let r#where = self.expect_keyword(state, T!["where"])?;

        let mut constraints = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);

        // Parse first constraint
        constraints.push(self.parse_where_constraint(state)?);

        // Parse remaining constraints
        while state.cursor.peek()?.kind == T![","] {
            commas.push(state.cursor.consume()?);
            constraints.push(self.parse_where_constraint(state)?);
        }

        Ok(WhereClause {
            r#where,
            constraints: TokenSeparatedSequence::new(constraints, commas),
        })
    }

    /// Parse a single where constraint (T is num)
    fn parse_where_constraint(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<WhereConstraint<'arena>, ParseError> {
        let parameter = self.parse_local_identifier(state)?;
        let r#is = self.expect_keyword(state, T!["is"])?;
        let hint = self.parse_type_hint(state)?;

        Ok(WhereConstraint {
            parameter,
            r#is,
            hint,
        })
    }

    /// Parse optional turbofish type arguments for expressions (foo::<int>)
    pub(crate) fn parse_optional_turbofish_type_arguments(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Option<TurbofishTypeArguments<'arena>>, ParseError> {
        if state.cursor.peek()?.kind != T!["::<"] {
            return Ok(None);
        }

        Ok(Some(self.parse_turbofish_type_arguments(state)?))
    }

    /// Parse turbofish type arguments for expressions (foo::<int>)
    pub(crate) fn parse_turbofish_type_arguments(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<TurbofishTypeArguments<'arena>, ParseError> {
        let double_colon_less_than = self.expect_span(state, T!["::<"])?;

        let mut hints = Vec::new_in(self.arena);
        let mut commas = Vec::new_in(self.arena);

        // Parse first type
        hints.push(self.parse_type_hint(state)?);

        // Parse remaining types
        while state.cursor.peek()?.kind == T![","] {
            commas.push(state.cursor.consume()?);
            hints.push(self.parse_type_hint(state)?);
        }

        let right_angle = {
            if let Some(token) = state.ignored_shift_at {
                // Consuming the second `>` from a previous `>>`
                state.cursor.eat(T![">>"])?;
                state.ignored_shift_at = None;
                Span::new(token.span.0, token.span.1 + 1, token.span.1 + 2)
            } else {
                let current = state.cursor.peek()?;
                if current.kind == T![">>"] {
                    // Found `>>`, split it: use first `>`, save second
                    state.ignored_shift_at = Some(current);
                    Span::new(current.span.0, current.span.1, current.span.1 + 1)
                } else {
                    // Normal single `>` token
                    self.expect_span(state, T![">"])?
                }
            }
        };

        Ok(TurbofishTypeArguments {
            double_colon_less_than,
            hints: TokenSeparatedSequence::new(hints, commas),
            right_angle,
        })
    }
}
