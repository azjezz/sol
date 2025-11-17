use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::TokenSeparatedSequence;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};

impl<'arena> Parser<'arena> {
    pub fn is_at_type_hint(&self, state: &mut ParserState<'_, 'arena>) -> Result<bool, ParseError> {
        Ok(matches!(
            state.cursor.peek()?.kind,
            T!["("
                | "dict"
                | "vec"
                | "null"
                | "bool"
                | "int"
                | "uint"
                | "float"
                | "string"
                | "char"
                | "void"
                | "never"
                | "mixed"
                | "static"
                | "self"
                | "enum"
                | "from"
                | Identifier
                | QualifiedIdentifier
                | FullyQualifiedIdentifier]
        ))
    }

    pub(crate) fn parse_type_hint(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<TypeHint<'arena>, ParseError> {
        let token = state.cursor.peek()?;

        let hint = match &token.kind {
            T!["("] => {
                let left_parenthesis = state.cursor.consume()?.span;

                // Check if this is a function type (fn keyword after opening paren)
                if state.cursor.peek()?.kind == T!["fn"] {
                    let r#fn = self.expect_keyword(state, T!["fn"])?;
                    let parameters_left_parenthesis = self.expect_span(state, T!["("])?;

                    // Parse function parameters
                    let mut parameters = bumpalo::vec![in self.arena];
                    let mut commas = bumpalo::vec![in self.arena];

                    if state.cursor.peek()?.kind != T![")"] {
                        // Parse first parameter
                        let variadic = if state.cursor.peek()?.kind == T!["..."] {
                            Some(state.cursor.consume()?.span)
                        } else {
                            None
                        };
                        let param_hint = self.parse_type_hint(state)?;
                        parameters.push(FunctionTypeParameter {
                            variadic,
                            hint: param_hint,
                        });

                        // Parse remaining parameters
                        while state.cursor.peek()?.kind == T![","] {
                            commas.push(state.cursor.consume()?);
                            let variadic = if state.cursor.peek()?.kind == T!["..."] {
                                Some(state.cursor.consume()?.span)
                            } else {
                                None
                            };
                            let param_hint = self.parse_type_hint(state)?;
                            parameters.push(FunctionTypeParameter {
                                variadic,
                                hint: param_hint,
                            });
                        }
                    }

                    let parameters_right_parenthesis = self.expect_span(state, T![")"])?;
                    let colon = self.expect_span(state, T![":"])?;
                    let return_type = self.arena.alloc(self.parse_type_hint(state)?);
                    let right_parenthesis = self.expect_span(state, T![")"])?;

                    TypeHint::Function {
                        left_parenthesis,
                        r#fn,
                        parameters_left_parenthesis,
                        parameters: TokenSeparatedSequence::new(parameters, commas),
                        parameters_right_parenthesis,
                        colon,
                        return_type,
                        right_parenthesis,
                    }
                } else {
                    // Could be tuple or parenthesized type
                    let first_hint = self.parse_type_hint(state)?;

                    // Check for comma - if present, it's a tuple
                    if state.cursor.peek()?.kind == T![","] {
                        let mut hints = bumpalo::vec![in self.arena; first_hint];
                        let mut commas = bumpalo::vec![in self.arena];

                        while state.cursor.peek()?.kind == T![","] {
                            commas.push(state.cursor.consume()?);

                            // Check if there's another type hint or just trailing comma
                            if state.cursor.peek()?.kind != T![")"] {
                                hints.push(self.parse_type_hint(state)?);
                            } else {
                                break;
                            }
                        }

                        let right_parenthesis = self.expect_span(state, T![")"])?;
                        TypeHint::Tuple {
                            left_parenthesis,
                            hints: TokenSeparatedSequence::new(hints, commas),
                            right_parenthesis,
                        }
                    } else {
                        // No comma, it's a parenthesized type
                        let right_parenthesis = self.expect_span(state, T![")"])?;
                        TypeHint::Parenthesized {
                            left_parenthesis,
                            hint: self.arena.alloc(first_hint),
                            right_parenthesis,
                        }
                    }
                }
            }
            T!["dict"] => {
                let keyword = self.expect_any_keyword(state)?;
                let type_arguments = self
                    .parse_optional_type_argument_list(state)?
                    .unwrap_or_else(|| TypeArgumentList {
                        left_angle: sol_span::Span::zero(),
                        hints: TokenSeparatedSequence::new(
                            bumpalo::vec![in self.arena],
                            bumpalo::vec![in self.arena],
                        ),
                        right_angle: sol_span::Span::zero(),
                    });
                TypeHint::Dict(keyword, type_arguments)
            }
            T!["vec"] => {
                let keyword = self.expect_any_keyword(state)?;
                let type_arguments = self
                    .parse_optional_type_argument_list(state)?
                    .unwrap_or_else(|| TypeArgumentList {
                        left_angle: sol_span::Span::zero(),
                        hints: TokenSeparatedSequence::new(
                            bumpalo::vec![in self.arena],
                            bumpalo::vec![in self.arena],
                        ),
                        right_angle: sol_span::Span::zero(),
                    });
                TypeHint::Vec(keyword, type_arguments)
            }
            T!["null"] => TypeHint::Null(self.expect_any_keyword(state)?),
            T!["bool"] => TypeHint::Bool(self.expect_any_keyword(state)?),
            T!["int"] => TypeHint::Int(self.expect_any_keyword(state)?),
            T!["uint"] => TypeHint::Uint(self.expect_any_keyword(state)?),
            T!["float"] => TypeHint::Float(self.expect_any_keyword(state)?),
            T!["string"] => TypeHint::String(self.expect_any_keyword(state)?),
            T!["char"] => TypeHint::Char(self.expect_any_keyword(state)?),
            T!["void"] => TypeHint::Void(self.expect_any_keyword(state)?),
            T!["never"] => TypeHint::Never(self.expect_any_keyword(state)?),
            T!["mixed"] => TypeHint::Mixed(self.expect_any_keyword(state)?),
            T!["static"] => TypeHint::Static(self.expect_any_keyword(state)?),
            T!["self"] => TypeHint::Self_(self.expect_any_keyword(state)?),
            T!["enum" | "from" | QualifiedIdentifier | FullyQualifiedIdentifier] => {
                let id = self.parse_identifier(state)?;
                let type_arguments = self.parse_optional_type_argument_list(state)?;
                TypeHint::Identifier(GenericIdentifier {
                    identifier: id,
                    type_arguments,
                })
            }
            T![Identifier] => {
                let id = self.parse_identifier(state)?;
                let type_arguments = self.parse_optional_type_argument_list(state)?;
                TypeHint::Identifier(GenericIdentifier {
                    identifier: id,
                    type_arguments,
                })
            }
            _ => {
                return Err(self.unexpected(
                    state,
                    Some(token),
                    T![
                        "(",
                        "vec",
                        "dict",
                        "null",
                        "bool",
                        "int",
                        "uint",
                        "float",
                        "string",
                        "char",
                        "void",
                        "never",
                        "mixed",
                        "enum",
                        "from",
                        Identifier,
                        QualifiedIdentifier,
                        FullyQualifiedIdentifier,
                    ],
                ));
            }
        };

        Ok(match state.cursor.peek()?.kind {
            T!["|"] => {
                let mut hints = bumpalo::vec![in self.arena; hint];
                while state.cursor.peek()?.kind == T!["|"] {
                    state.cursor.consume()?;
                    hints.push(self.parse_type_hint(state)?);
                }
                TypeHint::Union(hints)
            }
            T!["&"]
                if !matches!(
                    state.cursor.lookahead(1)?.map(|t| t.kind),
                    Some(T!["$variable"] | T!["..."] | T!["&"])
                ) =>
            {
                let mut hints = bumpalo::vec![in self.arena; hint];
                while state.cursor.peek()?.kind == T!["&"]
                    && !matches!(
                        state.cursor.lookahead(1)?.map(|t| t.kind),
                        Some(T!["$variable"] | T!["..."] | T!["&"])
                    )
                {
                    state.cursor.consume()?;
                    hints.push(self.parse_type_hint(state)?);
                }
                TypeHint::Intersection(hints)
            }
            _ => hint,
        })
    }
}
