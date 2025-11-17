use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_statement(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Statement<'arena>, ParseError> {
        Ok(match state.cursor.peek()?.kind {
            T!["namespace"] => Statement::Namespace(self.parse_namespace(state)?),
            T!["use"] => Statement::Use(self.parse_use(state)?),
            T!["return"] => Statement::Return(self.parse_return(state)?),
            T!["#["] => {
                let attributes = self.parse_attribute_list_sequence(state)?;
                let next = state.cursor.peek()?;
                let maybe_after = state.cursor.lookahead(1)?.map(|t| t.kind);

                match next.kind {
                    T!["interface"] => Statement::Interface(
                        self.parse_interface_with_attributes(state, attributes)?,
                    ),
                    T!["enum"] => {
                        Statement::Enum(self.parse_enum_with_attributes(state, attributes)?)
                    }
                    T!["class"] => {
                        Statement::Class(self.parse_class_with_attributes(state, attributes)?)
                    }
                    T!["const"] => {
                        Statement::Constant(self.parse_constant_with_attributes(state, attributes)?)
                    }
                    T!["function"] => {
                        // unlike when we have modifiers, here, we don't know if this is meant to be a closure or a function
                        self.parse_closure_or_function(state, attributes)?
                    }
                    T!["fn"] => Statement::Expression(ExpressionStatement {
                        expression: {
                            let expression = Expression::ArrowFunction(
                                self.parse_arrow_function_with_attributes(state, attributes)?,
                            );

                            self.arena.alloc(expression)
                        },
                        semicolon: self.expect_span(state, T![";"])?,
                    }),
                    T!["static"] if maybe_after == Some(T!["fn"]) => {
                        Statement::Expression(ExpressionStatement {
                            expression: self.arena.alloc(Expression::ArrowFunction(
                                self.parse_arrow_function_with_attributes(state, attributes)?,
                            )),
                            semicolon: self.expect_span(state, T![";"])?,
                        })
                    }
                    T!["static"] if maybe_after == Some(T!["function"]) => {
                        Statement::Expression(ExpressionStatement {
                            expression: {
                                let expression = Expression::Closure(
                                    self.parse_closure_with_attributes(state, attributes)?,
                                );

                                self.arena.alloc(expression)
                            },
                            semicolon: self.expect_span(state, T![";"])?,
                        })
                    }
                    kind if kind.is_modifier() => {
                        Statement::Class(self.parse_class_with_attributes(state, attributes)?)
                    }
                    _ => {
                        return Err(self.unexpected(
                            state,
                            Some(next),
                            T![
                                "interface",
                                "enum",
                                "class",
                                "function",
                                "fn",
                                "readonly",
                                "abstract",
                                "final",
                                "static",
                            ],
                        ));
                    }
                }
            }
            T!["interface"] => Statement::Interface(
                self.parse_interface_with_attributes(state, Sequence::empty(self.arena))?,
            ),
            T!["enum"] => Statement::Enum(
                self.parse_enum_with_attributes(state, Sequence::empty(self.arena))?,
            ),
            T!["class"] => Statement::Class(
                self.parse_class_with_attributes(state, Sequence::empty(self.arena))?,
            ),
            T!["function"] => {
                // just like when we have attributes, we don't know if this is meant to be a closure or a function
                self.parse_closure_or_function(state, Sequence::empty(self.arena))?
            }
            kind if kind.is_modifier()
                && !matches!(
                    state.cursor.lookahead(1)?.map(|t| t.kind),
                    Some(T!["::" | "(" | "->" | "?->" | "[" | "fn" | "function"])
                ) =>
            {
                Statement::Class(
                    self.parse_class_with_attributes(state, Sequence::empty(self.arena))?,
                )
            }
            T![";"] => Statement::Noop(state.cursor.eat(T![";"])?.span),
            T!["const"] => Statement::Constant(
                self.parse_constant_with_attributes(state, Sequence::empty(self.arena))?,
            ),
            T!["if"] => Statement::If(self.parse_if(state)?),
            T!["foreach"] => Statement::Foreach(self.parse_foreach(state)?),
            T!["for"] => Statement::For(self.parse_for(state)?),
            T!["while"] => Statement::While(self.parse_while(state)?),
            T!["do"] => Statement::DoWhile(self.parse_do_while(state)?),
            T!["continue"] => Statement::Continue(self.parse_continue(state)?),
            T!["break"] => Statement::Break(self.parse_break(state)?),
            T!["defer"] => Statement::Defer(self.parse_defer(state)?),
            T!["spawn"] => Statement::Spawn(self.parse_spawn(state)?),
            T!["{"] => Statement::Block(self.parse_block(state)?),
            T!["try"] => Statement::Try(self.parse_try(state)?),
            _ => Statement::Expression(ExpressionStatement {
                expression: {
                    let expression = self.parse_expression(state)?;

                    self.arena.alloc(expression)
                },
                semicolon: self.expect_span(state, T![";"])?,
            }),
        })
    }

    fn parse_closure_or_function(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<Statement<'arena>, ParseError> {
        Ok(
            match (
                state.cursor.lookahead(1)?.map(|t| t.kind),
                state.cursor.lookahead(2)?.map(|t| t.kind),
            ) {
                // if the next token is `(` or `&` followed by `(`, then we know this is a closure
                (Some(T!["("]), _) | (Some(T!["&"]), Some(T!["("])) => {
                    Statement::Expression(ExpressionStatement {
                        expression: {
                            let expression = Expression::Closure(
                                self.parse_closure_with_attributes(state, attributes)?,
                            );

                            self.arena.alloc(expression)
                        },
                        semicolon: self.expect_span(state, T![";"])?,
                    })
                }
                _ => {
                    // otherwise, we know this is a function
                    Statement::Function(self.parse_function_with_attributes(state, attributes)?)
                }
            },
        )
    }
}
