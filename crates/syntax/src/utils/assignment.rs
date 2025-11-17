use crate::ast::*;

#[inline]
pub fn get_assignment_from_expression<'a, 'arena>(
    expression: &'a Expression<'arena>,
) -> Option<&'a Assignment<'arena>> {
    match &expression {
        Expression::Assignment(assignment_operation) => Some(assignment_operation),
        Expression::Parenthesized(parenthesized) => {
            get_assignment_from_expression(parenthesized.expression)
        }
        Expression::Binary(operation) => get_assignment_from_expression(operation.lhs)
            .or_else(|| get_assignment_from_expression(operation.rhs)),
        Expression::UnaryPrefix(operation) => get_assignment_from_expression(operation.operand),
        Expression::UnaryPostfix(operation) => get_assignment_from_expression(operation.operand),
        Expression::Conditional(conditional) => {
            get_assignment_from_expression(conditional.condition)
                .or_else(|| {
                    conditional
                        .then
                        .as_ref()
                        .and_then(|then| get_assignment_from_expression(then))
                })
                .or_else(|| get_assignment_from_expression(conditional.r#else))
        }
        Expression::ArrayAccess(array_access) => get_assignment_from_expression(array_access.array)
            .or_else(|| get_assignment_from_expression(array_access.index)),
        Expression::ArrayAppend(array_append) => get_assignment_from_expression(array_append.array),
        Expression::Match(r#match) => {
            get_assignment_from_expression(r#match.expression).or_else(|| {
                r#match.arms.iter().find_map(|arm| match arm {
                    MatchArm::Expression(match_expression_arm) => match_expression_arm
                        .conditions
                        .iter()
                        .find_map(|condition| get_assignment_from_expression(condition))
                        .or_else(|| {
                            get_assignment_from_expression(match_expression_arm.expression)
                        }),
                    MatchArm::Default(match_default_arm) => {
                        get_assignment_from_expression(match_default_arm.expression)
                    }
                })
            })
        }
        Expression::Yield(r#yield) => match r#yield {
            Yield::Value(yield_value) => yield_value
                .value
                .as_ref()
                .and_then(|value| get_assignment_from_expression(value)),
            Yield::Pair(yield_pair) => get_assignment_from_expression(yield_pair.key)
                .or_else(|| get_assignment_from_expression(yield_pair.value)),
            Yield::From(yield_from) => get_assignment_from_expression(yield_from.iterator),
        },
        Expression::Throw(throw) => get_assignment_from_expression(throw.exception),
        Expression::Call(call) => match &call {
            Call::Function(function_call) => get_assignment_from_expression(function_call.function)
                .or_else(|| {
                    function_call.argument_list.arguments.iter().find_map(
                        |argument| match &argument {
                            Argument::Positional(positional_argument) => {
                                get_assignment_from_expression(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                get_assignment_from_expression(&named_argument.value)
                            }
                        },
                    )
                }),
            Call::Method(method_call) => get_assignment_from_expression(method_call.object)
                .or_else(|| {
                    method_call.argument_list.arguments.iter().find_map(
                        |argument| match &argument {
                            Argument::Positional(positional_argument) => {
                                get_assignment_from_expression(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                get_assignment_from_expression(&named_argument.value)
                            }
                        },
                    )
                }),
            Call::NullSafeMethod(null_safe_method_call) => {
                get_assignment_from_expression(null_safe_method_call.object).or_else(|| {
                    null_safe_method_call
                        .argument_list
                        .arguments
                        .iter()
                        .find_map(|argument| match &argument {
                            Argument::Positional(positional_argument) => {
                                get_assignment_from_expression(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                get_assignment_from_expression(&named_argument.value)
                            }
                        })
                })
            }
            Call::StaticMethod(static_method_call) => {
                get_assignment_from_expression(static_method_call.class).or_else(|| {
                    static_method_call
                        .argument_list
                        .arguments
                        .iter()
                        .find_map(|argument| match &argument {
                            Argument::Positional(positional_argument) => {
                                get_assignment_from_expression(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                get_assignment_from_expression(&named_argument.value)
                            }
                        })
                })
            }
        },
        Expression::Access(access) => match access {
            Access::Property(property_access) => {
                get_assignment_from_expression(property_access.object)
            }
            Access::NullSafeProperty(null_safe_property_access) => {
                get_assignment_from_expression(null_safe_property_access.object)
            }
            Access::StaticProperty(static_property_access) => {
                get_assignment_from_expression(static_property_access.class)
            }
            Access::ClassConstant(class_constant_access) => {
                get_assignment_from_expression(class_constant_access.class)
            }
        },
        Expression::ClosureCreation(closure_creation) => match closure_creation {
            ClosureCreation::Function(function_closure_creation) => {
                get_assignment_from_expression(function_closure_creation.function)
            }
            ClosureCreation::Method(method_closure_creation) => {
                get_assignment_from_expression(method_closure_creation.object)
            }
            ClosureCreation::StaticMethod(static_method_closure_creation) => {
                get_assignment_from_expression(static_method_closure_creation.class)
            }
        },
        Expression::Instantiation(instantiation) => {
            get_assignment_from_expression(instantiation.class).or_else(|| {
                instantiation.argument_list.as_ref().and_then(|arguments| {
                    arguments
                        .arguments
                        .iter()
                        .find_map(|argument| match &argument {
                            Argument::Positional(positional_argument) => {
                                get_assignment_from_expression(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                get_assignment_from_expression(&named_argument.value)
                            }
                        })
                })
            })
        }
        _ => None,
    }
}
