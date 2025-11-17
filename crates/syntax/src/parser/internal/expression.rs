use bumpalo::collections::Vec;
use either::Either;

use crate::T;
use crate::ast::ast::*;
use crate::error::ParseError;
use crate::parser::{Parser, ParserState};
use crate::token::Associativity;
use crate::token::GetPrecedence;
use crate::token::Precedence;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_expression(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Expression<'arena>, ParseError> {
        self.parse_expression_with_precedence(state, Precedence::Lowest)
    }

    pub(crate) fn parse_expression_with_precedence(
        &self,
        state: &mut ParserState<'_, 'arena>,
        precedence: Precedence,
    ) -> Result<Expression<'arena>, ParseError> {
        let mut left = self.parse_lhs_expression(state, precedence)?;

        while let Some(next) = state.cursor.lookahead(0)? {
            if !matches!(precedence, Precedence::Instanceof | Precedence::New)
                && !matches!(next.kind, T!["(" | "::" | "::<"])
                && let Expression::Identifier(identifier) = left
            {
                left = Expression::ConstantAccess(ConstantAccess { name: identifier });
            }

            // Stop parsing if the next token is a terminator.
            if matches!(next.kind, T![";"]) {
                break;
            }

            if next.kind.is_postfix() {
                let postfix_precedence = Precedence::postfix(&next.kind);
                if postfix_precedence < precedence {
                    break;
                }

                left = self.parse_postfix_expression(state, left, precedence)?;
            } else if next.kind.is_infix() {
                let infix_precedence = Precedence::infix(&next.kind);

                if infix_precedence < precedence {
                    break;
                }

                if infix_precedence == precedence
                    && let Some(Associativity::Left) = infix_precedence.associativity()
                {
                    break;
                }

                left = self.parse_infix_expression(state, left)?;
            } else {
                break;
            }
        }

        Ok(left)
    }

    #[inline]
    fn parse_lhs_expression(
        &self,
        state: &mut ParserState<'_, 'arena>,
        precedence: Precedence,
    ) -> Result<Expression<'arena>, ParseError> {
        let token = state.cursor.peek()?;
        let next = state.cursor.lookahead(1)?.map(|t| t.kind);

        let is_call = precedence != Precedence::New && matches!(next, Some(T!["("]));
        let is_call_or_access = is_call || matches!(next, Some(T!["[" | "::" | "->" | "?->"]));

        if token.kind.is_literal() && (!token.kind.is_keyword() || !is_call_or_access) {
            return self.parse_literal(state).map(Expression::Literal);
        }

        if token.kind.is_unary_prefix() {
            return self
                .parse_unary_prefix_operation(state)
                .map(Expression::UnaryPrefix);
        }

        if matches!(token.kind, T!["#["]) {
            return self
                .parse_arrow_function_or_closure(state)
                .map(|e| match e {
                    Either::Left(arrow_function) => Expression::ArrowFunction(arrow_function),
                    Either::Right(closure) => Expression::Closure(closure),
                });
        }

        if (matches!((token.kind, next), (T!["function" | "fn"], _))
            || matches!(
                (token.kind, next),
                (T!["static"], Some(T!["function" | "fn"]))
            ))
        {
            return self
                .parse_arrow_function_or_closure(state)
                .map(|e| match e {
                    Either::Left(arrow_function) => Expression::ArrowFunction(arrow_function),
                    Either::Right(closure) => Expression::Closure(closure),
                });
        }

        Ok(match (token.kind, next) {
            (T!["static"], _) => Expression::Static(self.expect_any_keyword(state)?),
            (T!["self"], _) if !is_call => Expression::Self_(self.expect_any_keyword(state)?),
            (T!["parent"], _) if !is_call => Expression::Parent(self.expect_any_keyword(state)?),
            (T!["new"], Some(T!["static"])) => {
                Expression::Instantiation(self.parse_instantiation(state)?)
            }
            (T!["new"], _) => Expression::Instantiation(self.parse_instantiation(state)?),
            (T!["async"], _) => Expression::Async(self.parse_async(state)?),
            (T!["await"], _) => Expression::Await(self.parse_await(state)?),
            (T!["concurrently"], _) => Expression::Concurrently(self.parse_concurrently(state)?),
            (T!["throw"], _) => Expression::Throw(self.parse_throw(state)?),
            (T!["yield"], _) => Expression::Yield(self.parse_yield(state)?),
            (T!["("], _) => {
                let left_parenthesis = self.expect_span(state, T!["("])?;

                // Parse first expression
                let first_expr = self.parse_expression(state)?;

                // Check next token to determine if this is a tuple or parenthesized expression
                let next = state.cursor.peek()?;

                match next.kind {
                    T![","] => {
                        // It's a tuple! Continue parsing as tuple
                        let mut elements = Vec::new_in(self.arena);
                        let mut commas = Vec::new_in(self.arena);

                        elements.push(first_expr);

                        // Parse remaining elements
                        while state.cursor.peek()?.kind == T![","] {
                            commas.push(state.cursor.consume()?);

                            // Check for trailing comma before )
                            if state.cursor.peek()?.kind == T![")"] {
                                break;
                            }

                            elements.push(self.parse_expression(state)?);
                        }

                        Expression::Tuple(Tuple {
                            left_parenthesis,
                            elements: crate::ast::sequence::TokenSeparatedSequence::new(
                                elements, commas,
                            ),
                            right_parenthesis: self.expect_span(state, T![")"])?,
                        })
                    }
                    T![")"] => {
                        // It's a parenthesized expression
                        Expression::Parenthesized(Parenthesized {
                            left_parenthesis,
                            expression: self.arena.alloc(first_expr),
                            right_parenthesis: self.expect_span(state, T![")"])?,
                        })
                    }
                    _ => {
                        // Unexpected token
                        return Err(self.unexpected(state, Some(next), &[T![","], T![")"]]));
                    }
                }
            }
            (T!["match"], Some(T!["("])) => Expression::Match(self.parse_match(state)?),
            (T!["vec"], _) => Expression::Vec(self.parse_vec_array(state)?),
            (T!["dict"], _) => Expression::Dict(self.parse_dict_array(state)?),
            (T!["$variable"], _) => self.parse_variable(state).map(Expression::Variable)?,
            (kind, ..)
                if matches!(
                    kind,
                    T![Identifier | QualifiedIdentifier | FullyQualifiedIdentifier]
                ) || kind.is_soft_reserved_identifier() =>
            {
                Expression::Identifier(self.parse_identifier(state)?)
            }
            _ => return Err(self.unexpected(state, Some(token), &[])),
        })
    }

    fn parse_arrow_function_or_closure(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Either<ArrowFunction<'arena>, Closure<'arena>>, ParseError> {
        let attributes = self.parse_attribute_list_sequence(state)?;

        let next = state.cursor.peek()?;
        let after = state.cursor.lookahead(1)?;

        Ok(match (next.kind, after.map(|t| t.kind)) {
            (T!["function"], _) | (T!["static"], Some(T!["function"])) => {
                Either::Right(self.parse_closure_with_attributes(state, attributes)?)
            }
            (T!["fn"], _) | (T!["static"], Some(T!["fn"])) => {
                Either::Left(self.parse_arrow_function_with_attributes(state, attributes)?)
            }
            _ => {
                return Err(self.unexpected(
                    state,
                    Some(next),
                    &[T!["function"], T!["fn"], T!["static"]],
                ));
            }
        })
    }

    fn parse_postfix_expression(
        &self,
        state: &mut ParserState<'_, 'arena>,
        lhs: Expression<'arena>,
        precedence: Precedence,
    ) -> Result<Expression<'arena>, ParseError> {
        let operator = state.cursor.peek()?;

        Ok(match operator.kind {
            T!["::<" | "("] => {
                // Parse optional turbofish generics first
                let type_arguments = self.parse_optional_turbofish_type_arguments(state)?;

                // Check if we have `(...)` closure creation
                if matches!(
                    (
                        state.cursor.lookahead(0)?.map(|t| t.kind),
                        state.cursor.lookahead(1)?.map(|t| t.kind),
                        state.cursor.lookahead(2)?.map(|t| t.kind)
                    ),
                    (Some(T!["("]), Some(T!["..."]), Some(T![")"])),
                ) {
                    Expression::ClosureCreation(ClosureCreation::Function(
                        FunctionClosureCreation {
                            function: self.arena.alloc(lhs),
                            type_arguments,
                            left_parenthesis: state.cursor.consume()?.span,
                            ellipsis: state.cursor.consume()?.span,
                            right_parenthesis: state.cursor.consume()?.span,
                        },
                    ))
                } else if state.cursor.peek()?.kind == T!["("] {
                    // Regular function call
                    Expression::Call(Call::Function(FunctionCall {
                        function: self.arena.alloc(lhs),
                        type_arguments,
                        argument_list: self.parse_argument_list(state)?,
                    }))
                } else {
                    // Turbofish without call - not valid, but return what we have
                    lhs
                }
            }
            T!["["] => {
                let left_bracket = state.cursor.consume()?.span;
                let next = state.cursor.peek()?;
                if matches!(next.kind, T!["]"]) {
                    Expression::ArrayAppend(ArrayAppend {
                        array: self.arena.alloc(lhs),
                        left_bracket,
                        right_bracket: state.cursor.consume()?.span,
                    })
                } else {
                    Expression::ArrayAccess(ArrayAccess {
                        array: self.arena.alloc(lhs),
                        left_bracket,
                        index: {
                            let expression = self.parse_expression(state)?;

                            self.arena.alloc(expression)
                        },
                        right_bracket: state.cursor.eat(T!["]"])?.span,
                    })
                }
            }
            T!["::"] => {
                let double_colon = state.cursor.consume()?.span;
                // For static access, we need to distinguish between:
                // - Foo::BAR (constant) or Foo::bar() (static method call) - identifier
                // - Foo::$bar (static property) - variable
                let identifier_or_variable = if state.cursor.peek()?.kind == T!["$"] {
                    Either::Right(self.parse_variable(state)?)
                } else {
                    Either::Left(self.parse_local_identifier(state)?)
                };
                let current = state.cursor.peek()?;

                if Precedence::CallDim > precedence && matches!(current.kind, T!["("]) {
                    // Static method call or static method closure creation
                    // Variables are not allowed for method calls, only identifiers
                    let method = match identifier_or_variable {
                        Either::Left(identifier) => identifier,
                        Either::Right(_) => {
                            return Err(ParseError::UnexpectedToken(
                                vec![crate::token::TokenKind::Identifier],
                                current.kind,
                                current.span,
                            ));
                        }
                    };

                    // Parse optional generics (Method::<T>)
                    let type_arguments = self.parse_optional_turbofish_type_arguments(state)?;

                    if matches!(
                        (
                            state.cursor.lookahead(1)?.map(|t| t.kind),
                            state.cursor.lookahead(2)?.map(|t| t.kind)
                        ),
                        (Some(T!["..."]), Some(T![")"]))
                    ) {
                        Expression::ClosureCreation(ClosureCreation::StaticMethod(
                            StaticMethodClosureCreation {
                                class: self.arena.alloc(lhs),
                                double_colon,
                                method,
                                type_arguments,
                                left_parenthesis: state.cursor.consume()?.span,
                                ellipsis: state.cursor.consume()?.span,
                                right_parenthesis: state.cursor.consume()?.span,
                            },
                        ))
                    } else {
                        let arguments = self.parse_argument_list(state)?;

                        Expression::Call(Call::StaticMethod(StaticMethodCall {
                            class: self.arena.alloc(lhs),
                            double_colon,
                            method,
                            type_arguments,
                            argument_list: arguments,
                        }))
                    }
                } else {
                    match identifier_or_variable {
                        Either::Left(identifier) => {
                            Expression::Access(Access::ClassConstant(ClassConstantAccess {
                                class: self.arena.alloc(lhs),
                                double_colon,
                                constant: identifier,
                            }))
                        }
                        Either::Right(variable) => {
                            Expression::Access(Access::StaticProperty(StaticPropertyAccess {
                                class: self.arena.alloc(lhs),
                                double_colon,
                                property: variable,
                            }))
                        }
                    }
                }
            }
            T!["->"] => {
                let arrow = state.cursor.consume()?.span;
                let property = self.parse_local_identifier(state)?;

                // Parse optional generics (method::<T>)
                let type_arguments = self.parse_optional_turbofish_type_arguments(state)?;

                if Precedence::CallDim > precedence
                    && matches!(state.cursor.lookahead(0)?.map(|t| t.kind), Some(T!["("]))
                {
                    if matches!(
                        (
                            state.cursor.lookahead(1)?.map(|t| t.kind),
                            state.cursor.lookahead(2)?.map(|t| t.kind)
                        ),
                        (Some(T!["..."]), Some(T![")"]))
                    ) {
                        Expression::ClosureCreation(ClosureCreation::Method(
                            MethodClosureCreation {
                                object: self.arena.alloc(lhs),
                                arrow,
                                method: property,
                                type_arguments,
                                left_parenthesis: state.cursor.consume()?.span,
                                ellipsis: state.cursor.consume()?.span,
                                right_parenthesis: state.cursor.consume()?.span,
                            },
                        ))
                    } else {
                        Expression::Call(Call::Method(MethodCall {
                            object: self.arena.alloc(lhs),
                            arrow,
                            method: property,
                            type_arguments,
                            argument_list: self.parse_argument_list(state)?,
                        }))
                    }
                } else {
                    Expression::Access(Access::Property(PropertyAccess {
                        object: self.arena.alloc(lhs),
                        arrow,
                        property,
                    }))
                }
            }
            T!["?->"] => {
                let question_mark_arrow = state.cursor.consume()?.span;
                let property = self.parse_local_identifier(state)?;

                // Parse optional generics (method::<T>)
                let type_arguments = self.parse_optional_turbofish_type_arguments(state)?;

                if Precedence::CallDim > precedence
                    && matches!(state.cursor.lookahead(0)?.map(|t| t.kind), Some(T!["("]))
                {
                    Expression::Call(Call::NullSafeMethod(NullSafeMethodCall {
                        object: self.arena.alloc(lhs),
                        question_mark_arrow,
                        method: property,
                        type_arguments,
                        argument_list: self.parse_argument_list(state)?,
                    }))
                } else {
                    Expression::Access(Access::NullSafeProperty(NullSafePropertyAccess {
                        object: self.arena.alloc(lhs),
                        question_mark_arrow,
                        property,
                    }))
                }
            }
            T!["++"] => Expression::UnaryPostfix(UnaryPostfix {
                operand: self.arena.alloc(lhs),
                operator: UnaryPostfixOperator::PostIncrement(state.cursor.consume()?.span),
            }),
            T!["--"] => Expression::UnaryPostfix(UnaryPostfix {
                operand: self.arena.alloc(lhs),
                operator: UnaryPostfixOperator::PostDecrement(state.cursor.consume()?.span),
            }),
            _ => unreachable!(),
        })
    }

    fn parse_infix_expression(
        &self,
        state: &mut ParserState<'_, 'arena>,
        lhs: Expression<'arena>,
    ) -> Result<Expression<'arena>, ParseError> {
        let operator = state.cursor.peek()?;

        Ok(match operator.kind {
            T!["??"] => {
                let qq = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::NullCoalesce)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::NullCoalesce(qq),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["?"] => {
                if matches!(state.cursor.lookahead(1)?.map(|t| t.kind), Some(T![":"])) {
                    Expression::Conditional(Conditional {
                        condition: self.arena.alloc(lhs),
                        question_mark: state.cursor.consume()?.span,
                        then: None,
                        colon: state.cursor.consume()?.span,
                        r#else: self.arena.alloc(self.parse_expression_with_precedence(
                            state,
                            Precedence::ElvisOrConditional,
                        )?),
                    })
                } else {
                    Expression::Conditional(Conditional {
                        condition: self.arena.alloc(lhs),
                        question_mark: state.cursor.consume()?.span,
                        then: Some({
                            let expression = self.parse_expression(state)?;

                            self.arena.alloc(expression)
                        }),
                        colon: self.expect_span(state, T![":"])?,
                        r#else: self.arena.alloc(self.parse_expression_with_precedence(
                            state,
                            Precedence::ElvisOrConditional,
                        )?),
                    })
                }
            }
            T!["+"] => Expression::Binary(Binary {
                lhs: self.arena.alloc(lhs),
                operator: BinaryOperator::Addition(state.cursor.consume()?.span),
                rhs: {
                    let expression =
                        self.parse_expression_with_precedence(state, Precedence::AddSub)?;
                    self.arena.alloc(expression)
                },
            }),
            T!["-"] => Expression::Binary(Binary {
                lhs: self.arena.alloc(lhs),
                operator: BinaryOperator::Subtraction(state.cursor.consume()?.span),
                rhs: {
                    let expression =
                        self.parse_expression_with_precedence(state, Precedence::AddSub)?;
                    self.arena.alloc(expression)
                },
            }),
            T!["*"] => Expression::Binary(Binary {
                lhs: self.arena.alloc(lhs),
                operator: BinaryOperator::Multiplication(state.cursor.consume()?.span),
                rhs: {
                    let expression =
                        self.parse_expression_with_precedence(state, Precedence::MulDivMod)?;
                    self.arena.alloc(expression)
                },
            }),
            T!["/"] => Expression::Binary(Binary {
                lhs: self.arena.alloc(lhs),
                operator: BinaryOperator::Division(state.cursor.consume()?.span),
                rhs: {
                    let expression =
                        self.parse_expression_with_precedence(state, Precedence::MulDivMod)?;
                    self.arena.alloc(expression)
                },
            }),
            T!["%"] => Expression::Binary(Binary {
                lhs: self.arena.alloc(lhs),
                operator: BinaryOperator::Modulo(state.cursor.consume()?.span),
                rhs: {
                    let expression =
                        self.parse_expression_with_precedence(state, Precedence::MulDivMod)?;
                    self.arena.alloc(expression)
                },
            }),
            T!["**"] => Expression::Binary(Binary {
                lhs: self.arena.alloc(lhs),
                operator: BinaryOperator::Exponentiation(state.cursor.consume()?.span),
                rhs: {
                    let expression =
                        self.parse_expression_with_precedence(state, Precedence::Pow)?;
                    self.arena.alloc(expression)
                },
            }),
            T!["="] => {
                let operator = AssignmentOperator::Assign(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;
                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["+="] => {
                let operator = AssignmentOperator::Addition(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["-="] => {
                let operator = AssignmentOperator::Subtraction(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["*="] => {
                let operator = AssignmentOperator::Multiplication(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["/="] => {
                let operator = AssignmentOperator::Division(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["%="] => {
                let operator = AssignmentOperator::Modulo(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["**="] => {
                let operator = AssignmentOperator::Exponentiation(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["&="] => {
                let operator = AssignmentOperator::BitwiseAnd(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["|="] => {
                let operator = AssignmentOperator::BitwiseOr(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["^="] => {
                let operator = AssignmentOperator::BitwiseXor(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["<<="] => {
                let operator = AssignmentOperator::LeftShift(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T![">>="] => {
                let operator = AssignmentOperator::RightShift(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["??="] => {
                let operator = AssignmentOperator::Coalesce(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T![".="] => {
                let operator = AssignmentOperator::Concat(state.cursor.consume()?.span);
                let rhs = self.parse_expression_with_precedence(state, Precedence::Assignment)?;

                self.create_assignment_expression(lhs, operator, rhs)
            }
            T!["&"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::BitwiseAnd)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::BitwiseAnd(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["|"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::BitwiseOr)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::BitwiseOr(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["^"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::BitwiseXor)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::BitwiseXor(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["<<"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::BitShift)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::LeftShift(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T![">>"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::BitShift)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::RightShift(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["=="] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Equality)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::Equal(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["==="] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Equality)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::Identical(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["!="] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Equality)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::NotEqual(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["!=="] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Equality)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::NotIdentical(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["<"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Comparison)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::LessThan(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T![">"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Comparison)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::GreaterThan(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["<="] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Comparison)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::LessThanOrEqual(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T![">="] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Comparison)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::GreaterThanOrEqual(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["<=>"] => {
                let operator = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Equality)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::Spaceship(operator),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["&&"] => {
                let and = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::And)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::And(and),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["||"] => {
                let or = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Or)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::Or(or),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["."] => {
                let dot = state.cursor.consume()?.span;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Concat)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::StringConcat(dot),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["instanceof"] => {
                let instanceof = self.expect_any_keyword(state)?;
                let rhs = self.parse_expression_with_precedence(state, Precedence::Instanceof)?;

                Expression::Binary(Binary {
                    lhs: self.arena.alloc(lhs),
                    operator: BinaryOperator::Instanceof(instanceof),
                    rhs: self.arena.alloc(rhs),
                })
            }
            T!["|>"] => {
                let operator = state.cursor.consume()?.span;
                let callable = self.parse_expression_with_precedence(state, Precedence::Pipe)?;

                Expression::Pipe(Pipe {
                    input: self.arena.alloc(lhs),
                    operator,
                    callable: self.arena.alloc(callable),
                })
            }
            _ => unreachable!(),
        })
    }

    ///
    /// In PHP, assignment operations have right-to-left associativity. This function
    /// takes the left-hand side expression (`lhs`), the assignment operator, and the
    /// right-hand side expression (`rhs`) and constructs an `Expression` that represents
    /// the assignment while applying the correct associativity.
    ///
    /// This ensures that when an assignment is nested within another expression, the assignment
    /// is applied to the rightmost operand of the parent expression.
    ///
    /// For example:
    ///
    ///  * `($x == $y) = $z` is transformed to `$x == ($y = $z)`
    ///  * `($x && $y) = $z` is transformed to `$x && ($y = $z)`
    ///  * `($x + $y) = $z` is transformed to `$x + ($y = $z)`
    ///  * `((string) $bar) = $foo` is transformed to `(string) ($bar = $foo)`
    fn create_assignment_expression(
        &self,
        lhs: Expression<'arena>,
        operator: AssignmentOperator,
        rhs: Expression<'arena>,
    ) -> Expression<'arena> {
        match lhs {
            Expression::UnaryPrefix(prefix) => {
                if !prefix.operator.is_increment_or_decrement()
                    && Precedence::Assignment < prefix.operator.precedence()
                {
                    // make `(--$x) = $y` into `--($x = $y)`
                    let UnaryPrefix {
                        operator: prefix_operator,
                        operand,
                    } = prefix;

                    Expression::UnaryPrefix(UnaryPrefix {
                        operator: prefix_operator,
                        operand: self.arena.alloc(self.create_assignment_expression(
                            operand.clone(),
                            operator,
                            rhs,
                        )),
                    })
                } else {
                    Expression::Assignment(Assignment {
                        lhs: self.arena.alloc(Expression::UnaryPrefix(prefix)),
                        operator,
                        rhs: self.arena.alloc(rhs),
                    })
                }
            }
            Expression::Binary(operation) => {
                let assignment_precedence = Precedence::Assignment;
                let binary_precedence = operation.operator.precedence();

                if assignment_precedence < binary_precedence {
                    // make `($x == $y) = $z` into `$x == ($y = $z)`
                    let Binary {
                        lhs: binary_lhs,
                        operator: binary_operator,
                        rhs: binary_rhs,
                    } = operation;

                    Expression::Binary(Binary {
                        lhs: binary_lhs,
                        operator: binary_operator,
                        rhs: self.arena.alloc(self.create_assignment_expression(
                            binary_rhs.clone(),
                            operator,
                            rhs,
                        )),
                    })
                } else {
                    Expression::Assignment(Assignment {
                        lhs: self.arena.alloc(Expression::Binary(operation)),
                        operator,
                        rhs: self.arena.alloc(rhs),
                    })
                }
            }
            Expression::Conditional(conditional) => {
                let Conditional {
                    condition,
                    question_mark,
                    then,
                    colon,
                    r#else,
                } = conditional;

                Expression::Conditional(Conditional {
                    condition,
                    question_mark,
                    then,
                    colon,
                    r#else: self.arena.alloc(self.create_assignment_expression(
                        r#else.clone(),
                        operator,
                        rhs,
                    )),
                })
            }
            _ => Expression::Assignment(Assignment {
                lhs: self.arena.alloc(lhs),
                operator,
                rhs: self.arena.alloc(rhs),
            }),
        }
    }
}
