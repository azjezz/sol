use crate::ast::*;
use crate::utils::control_flow::ControlFlow;

pub mod assignment;
pub mod condition;
pub mod control_flow;
pub mod definition;
pub mod reference;

#[inline]
pub fn find_returns_in_block<'ast, 'arena>(
    block: &'ast Block<'arena>,
) -> std::vec::Vec<&'ast Return<'arena>> {
    let mut returns = vec![];
    for control_flow in control_flow::find_control_flows_in_block(block) {
        if let ControlFlow::Return(r#return) = control_flow {
            returns.push(r#return);
        }
    }

    returns
}

#[inline]
pub fn find_returns_in_statement<'ast, 'arena>(
    statement: &'ast Statement<'arena>,
) -> std::vec::Vec<&'ast Return<'arena>> {
    let mut returns = vec![];
    for control_flow in control_flow::find_control_flows_in_statement(statement) {
        if let ControlFlow::Return(r#return) = control_flow {
            returns.push(r#return);
        }
    }

    returns
}

#[inline]
pub fn block_has_throws<'ast, 'arena>(block: &'ast Block<'arena>) -> bool {
    for control_flow in control_flow::find_control_flows_in_block(block) {
        if let ControlFlow::Throw(_) = control_flow {
            return true;
        }
    }

    false
}

#[inline]
pub fn statement_has_throws<'ast, 'arena>(statement: &'ast Statement<'arena>) -> bool {
    for control_flow in control_flow::find_control_flows_in_statement(statement) {
        if let ControlFlow::Throw(_) = control_flow {
            return true;
        }
    }

    false
}

#[inline]
pub fn expression_has_throws<'ast, 'arena>(expression: &'ast Expression<'arena>) -> bool {
    for control_flow in control_flow::find_control_flows_in_expression(expression) {
        if let ControlFlow::Throw(_) = control_flow {
            return true;
        }
    }

    false
}

#[inline]
pub fn block_has_yield(block: &Block) -> bool {
    for statement in block.statements.iter() {
        if statement_has_yield(statement) {
            return true;
        }
    }

    false
}

#[inline]
pub fn statement_has_yield(statement: &Statement) -> bool {
    match statement {
        Statement::Namespace(namespace) => {
            for statement in namespace.statements().iter() {
                if statement_has_yield(statement) {
                    return true;
                }
            }

            false
        }
        Statement::Block(block) => block_has_yield(block),
        Statement::Try(r#try) => {
            if r#try.block.statements.iter().any(statement_has_yield)
                || r#try
                    .catch_clauses
                    .iter()
                    .any(|catch| block_has_yield(&catch.block))
            {
                return true;
            }

            for catch in r#try.catch_clauses.iter() {
                if block_has_yield(&catch.block) {
                    return true;
                }
            }

            if let Some(finally) = &r#try.finally_clause
                && block_has_yield(&finally.block)
            {
                return true;
            }

            false
        }
        Statement::Foreach(foreach) => match foreach.body {
            Statement::Block(block) => block.statements.iter().any(statement_has_yield),
            statement => statement_has_yield(statement),
        },
        Statement::For(r#for) => match r#for.body {
            Statement::Block(block) => block.statements.iter().any(statement_has_yield),
            statement => statement_has_yield(statement),
        },
        Statement::While(r#while) => match r#while.body {
            Statement::Block(block) => block.statements.iter().any(statement_has_yield),
            statement => statement_has_yield(statement),
        },
        Statement::DoWhile(do_while) => statement_has_yield(do_while.statement),
        Statement::If(r#if) => {
            if statement_has_yield(r#if.body.statement) {
                return true;
            }

            if let Some(else_clause) = &r#if.body.else_clause
                && statement_has_yield(else_clause.statement)
            {
                return true;
            }

            false
        }
        Statement::Expression(expression) => expression_has_yield(expression.expression),
        _ => false,
    }
}

#[inline]
pub fn expression_has_yield(expression: &Expression) -> bool {
    match &expression {
        Expression::Parenthesized(parenthesized) => expression_has_yield(parenthesized.expression),
        Expression::Literal(_) => false,
        Expression::Binary(operation) => {
            expression_has_yield(operation.lhs) || expression_has_yield(operation.rhs)
        }
        Expression::UnaryPrefix(operation) => expression_has_yield(operation.operand),
        Expression::UnaryPostfix(operation) => expression_has_yield(operation.operand),
        Expression::Assignment(assignment_operation) => {
            expression_has_yield(assignment_operation.lhs)
                || expression_has_yield(assignment_operation.rhs)
        }
        Expression::Conditional(conditional) => {
            expression_has_yield(conditional.condition)
                || conditional
                    .then
                    .as_ref()
                    .map(|e| expression_has_yield(e))
                    .unwrap_or(false)
                || expression_has_yield(conditional.r#else)
        }
        Expression::ArrayAccess(array_access) => {
            expression_has_yield(array_access.array) || expression_has_yield(array_access.index)
        }
        Expression::ArrayAppend(array_append) => expression_has_yield(array_append.array),
        Expression::Match(r#match) => {
            expression_has_yield(r#match.expression)
                || r#match.arms.iter().any(|arm| match arm {
                    MatchArm::Expression(match_expression_arm) => {
                        match_expression_arm
                            .conditions
                            .iter()
                            .any(expression_has_yield)
                            || expression_has_yield(match_expression_arm.expression)
                    }
                    MatchArm::Default(match_default_arm) => {
                        expression_has_yield(match_default_arm.expression)
                    }
                })
        }
        Expression::Throw(throw) => expression_has_yield(throw.exception),
        Expression::Call(call) => match call {
            Call::Function(function_call) => {
                expression_has_yield(function_call.function)
                    || function_call
                        .argument_list
                        .arguments
                        .iter()
                        .any(|argument| match argument {
                            Argument::Positional(positional_argument) => {
                                expression_has_yield(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                expression_has_yield(&named_argument.value)
                            }
                        })
            }
            Call::Method(method_call) => {
                expression_has_yield(method_call.object)
                    || method_call
                        .argument_list
                        .arguments
                        .iter()
                        .any(|argument| match argument {
                            Argument::Positional(positional_argument) => {
                                expression_has_yield(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                expression_has_yield(&named_argument.value)
                            }
                        })
            }
            Call::NullSafeMethod(null_safe_method_call) => {
                expression_has_yield(null_safe_method_call.object)
                    || null_safe_method_call
                        .argument_list
                        .arguments
                        .iter()
                        .any(|argument| match argument {
                            Argument::Positional(positional_argument) => {
                                expression_has_yield(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                expression_has_yield(&named_argument.value)
                            }
                        })
            }
            Call::StaticMethod(static_method_call) => {
                expression_has_yield(static_method_call.class)
                    || static_method_call
                        .argument_list
                        .arguments
                        .iter()
                        .any(|argument| match argument {
                            Argument::Positional(positional_argument) => {
                                expression_has_yield(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                expression_has_yield(&named_argument.value)
                            }
                        })
            }
        },
        Expression::Access(access) => match access {
            Access::Property(property_access) => expression_has_yield(property_access.object),
            Access::NullSafeProperty(null_safe_property_access) => {
                expression_has_yield(null_safe_property_access.object)
            }
            Access::StaticProperty(static_property_access) => {
                expression_has_yield(static_property_access.class)
            }
            Access::ClassConstant(class_constant_access) => {
                expression_has_yield(class_constant_access.class)
            }
        },
        Expression::ClosureCreation(closure_creation) => match closure_creation {
            ClosureCreation::Function(function_closure_creation) => {
                expression_has_yield(function_closure_creation.function)
            }
            ClosureCreation::Method(method_closure_creation) => {
                expression_has_yield(method_closure_creation.object)
            }
            ClosureCreation::StaticMethod(static_method_closure_creation) => {
                expression_has_yield(static_method_closure_creation.class)
            }
        },
        Expression::Instantiation(instantiation) => {
            expression_has_yield(instantiation.class)
                || instantiation
                    .argument_list
                    .as_ref()
                    .map(|arguments| {
                        arguments.arguments.iter().any(|argument| match argument {
                            Argument::Positional(positional_argument) => {
                                expression_has_yield(&positional_argument.value)
                            }
                            Argument::Named(named_argument) => {
                                expression_has_yield(&named_argument.value)
                            }
                        })
                    })
                    .unwrap_or(false)
        }
        Expression::Yield(_) => true,
        _ => false,
    }
}
