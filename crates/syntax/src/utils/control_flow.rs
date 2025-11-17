use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlFlow<'ast, 'arena> {
    Return(&'ast Return<'arena>),
    Throw(&'ast Throw<'arena>),
    Continue(&'ast Continue<'arena>),
    Break(&'ast Break<'arena>),
}

impl HasSpan for ControlFlow<'_, '_> {
    fn span(&self) -> Span {
        match self {
            ControlFlow::Return(r#return) => r#return.span(),
            ControlFlow::Throw(throw) => throw.span(),
            ControlFlow::Continue(r#continue) => r#continue.span(),
            ControlFlow::Break(r#break) => r#break.span(),
        }
    }
}

#[inline]
pub fn find_control_flows_in_block<'ast, 'arena>(
    block: &'ast Block<'arena>,
) -> std::vec::Vec<ControlFlow<'ast, 'arena>> {
    let mut controls = vec![];

    for statement in block.statements.iter() {
        controls.extend(find_control_flows_in_statement(statement));
    }

    controls
}

#[inline]
pub fn find_control_flows_in_statement<'ast, 'arena>(
    statement: &'ast Statement<'arena>,
) -> std::vec::Vec<ControlFlow<'ast, 'arena>> {
    let mut controls = vec![];

    match statement {
        Statement::Namespace(namespace) => {
            for statement in namespace.statements().iter() {
                controls.extend(find_control_flows_in_statement(statement));
            }
        }
        Statement::Block(block) => {
            controls.extend(find_control_flows_in_block(block));
        }
        Statement::Try(r#try) => {
            controls.extend(find_control_flows_in_block(&r#try.block));

            for catch in r#try.catch_clauses.iter() {
                controls.extend(find_control_flows_in_block(&catch.block));
            }

            if let Some(finally) = &r#try.finally_clause {
                controls.extend(find_control_flows_in_block(&finally.block));
            }
        }
        Statement::Foreach(foreach) => {
            controls.extend(find_control_flows_in_expression(foreach.expression));
            match &foreach.target {
                ForeachTarget::Value(foreach_value_target) => {
                    controls.extend(find_control_flows_in_expression(foreach_value_target.value));
                }
                ForeachTarget::KeyValue(foreach_key_value_target) => {
                    controls.extend(find_control_flows_in_expression(
                        foreach_key_value_target.key,
                    ));
                    controls.extend(find_control_flows_in_expression(
                        foreach_key_value_target.value,
                    ));
                }
            }

            controls.extend(find_control_flows_in_statement(foreach.body));
        }
        Statement::For(r#for) => {
            for initialization in r#for.initializations.iter() {
                controls.extend(find_control_flows_in_expression(initialization));
            }

            for condition in r#for.conditions.iter() {
                controls.extend(find_control_flows_in_expression(condition));
            }

            for increment in r#for.increments.iter() {
                controls.extend(find_control_flows_in_expression(increment));
            }

            controls.extend(find_control_flows_in_statement(r#for.body));
        }
        Statement::While(r#while) => {
            controls.extend(find_control_flows_in_expression(r#while.condition));
            controls.extend(find_control_flows_in_statement(r#while.body));
        }
        Statement::DoWhile(do_while) => {
            controls.extend(find_control_flows_in_expression(do_while.condition));
            controls.extend(find_control_flows_in_statement(do_while.statement));
        }
        Statement::If(r#if) => {
            controls.extend(find_control_flows_in_expression(r#if.condition));
            controls.extend(find_control_flows_in_statement(r#if.body.statement));
            if let Some(else_clause) = &r#if.body.else_clause {
                controls.extend(find_control_flows_in_statement(else_clause.statement));
            }
        }
        Statement::Return(r#return) => {
            controls.push(ControlFlow::Return(r#return));
            if let Some(value) = &r#return.value {
                controls.extend(find_control_flows_in_expression(value));
            }
        }
        Statement::Continue(r#continue) => {
            controls.push(ControlFlow::Continue(r#continue));
            if let Some(level) = &r#continue.level {
                controls.extend(find_control_flows_in_expression(level));
            }
        }
        Statement::Break(r#break) => {
            controls.push(ControlFlow::Break(r#break));
            if let Some(level) = &r#break.level {
                controls.extend(find_control_flows_in_expression(level));
            }
        }
        Statement::Expression(expression_statement) => {
            controls.extend(find_control_flows_in_expression(
                expression_statement.expression,
            ));
        }
        _ => {}
    }

    controls
}

#[inline]
pub fn find_control_flows_in_expression<'ast, 'arena>(
    expression: &'ast Expression<'arena>,
) -> std::vec::Vec<ControlFlow<'ast, 'arena>> {
    let mut controls = vec![];

    match expression {
        Expression::Binary(binary) => {
            controls.extend(find_control_flows_in_expression(binary.lhs));
            controls.extend(find_control_flows_in_expression(binary.rhs));
        }
        Expression::UnaryPrefix(unary_prefix) => {
            controls.extend(find_control_flows_in_expression(unary_prefix.operand));
        }
        Expression::UnaryPostfix(unary_postfix) => {
            controls.extend(find_control_flows_in_expression(unary_postfix.operand));
        }
        Expression::Parenthesized(parenthesized) => {
            controls.extend(find_control_flows_in_expression(parenthesized.expression));
        }
        Expression::Assignment(assignment) => {
            controls.extend(find_control_flows_in_expression(assignment.lhs));
            controls.extend(find_control_flows_in_expression(assignment.rhs));
        }
        Expression::Conditional(conditional) => {
            controls.extend(find_control_flows_in_expression(conditional.condition));
            if let Some(then) = &conditional.then {
                controls.extend(find_control_flows_in_expression(then));
            }

            controls.extend(find_control_flows_in_expression(conditional.r#else));
        }
        Expression::ArrayAccess(array_access) => {
            controls.extend(find_control_flows_in_expression(array_access.array));
            controls.extend(find_control_flows_in_expression(array_access.index));
        }
        Expression::ArrayAppend(array_append) => {
            controls.extend(find_control_flows_in_expression(array_append.array));
        }
        Expression::Match(r#match) => {
            controls.extend(find_control_flows_in_expression(r#match.expression));
            for arm in r#match.arms.iter() {
                match arm {
                    MatchArm::Expression(match_expression_arm) => {
                        for condition in match_expression_arm.conditions.iter() {
                            controls.extend(find_control_flows_in_expression(condition));
                        }

                        controls.extend(find_control_flows_in_expression(
                            match_expression_arm.expression,
                        ));
                    }
                    MatchArm::Default(match_default_arm) => {
                        controls.extend(find_control_flows_in_expression(
                            match_default_arm.expression,
                        ));
                    }
                }
            }
        }
        Expression::Yield(r#yield) => match r#yield {
            Yield::Value(yield_value) => {
                if let Some(value) = &yield_value.value {
                    controls.extend(find_control_flows_in_expression(value));
                }
            }
            Yield::Pair(yield_pair) => {
                controls.extend(find_control_flows_in_expression(yield_pair.key));
                controls.extend(find_control_flows_in_expression(yield_pair.value));
            }
            Yield::From(yield_from) => {
                controls.extend(find_control_flows_in_expression(yield_from.iterator));
            }
        },
        Expression::Throw(throw) => {
            controls.push(ControlFlow::Throw(throw));
        }
        Expression::Call(call) => match call {
            Call::Function(function_call) => {
                controls.extend(find_control_flows_in_expression(function_call.function));
                for argument in function_call.argument_list.arguments.iter() {
                    controls.extend(find_control_flows_in_expression(argument.value()));
                }
            }
            Call::Method(method_call) => {
                controls.extend(find_control_flows_in_expression(method_call.object));

                for argument in method_call.argument_list.arguments.iter() {
                    controls.extend(find_control_flows_in_expression(argument.value()));
                }
            }
            Call::NullSafeMethod(null_safe_method_call) => {
                controls.extend(find_control_flows_in_expression(
                    null_safe_method_call.object,
                ));

                for argument in null_safe_method_call.argument_list.arguments.iter() {
                    controls.extend(find_control_flows_in_expression(argument.value()));
                }
            }
            Call::StaticMethod(static_method_call) => {
                controls.extend(find_control_flows_in_expression(static_method_call.class));

                for argument in static_method_call.argument_list.arguments.iter() {
                    controls.extend(find_control_flows_in_expression(argument.value()));
                }
            }
        },
        Expression::Access(access) => match access {
            Access::Property(property_access) => {
                controls.extend(find_control_flows_in_expression(property_access.object));
            }
            Access::NullSafeProperty(null_safe_property_access) => {
                controls.extend(find_control_flows_in_expression(
                    null_safe_property_access.object,
                ));
            }
            Access::StaticProperty(static_property_access) => {
                controls.extend(find_control_flows_in_expression(
                    static_property_access.class,
                ));
            }
            Access::ClassConstant(class_constant_access) => {
                controls.extend(find_control_flows_in_expression(
                    class_constant_access.class,
                ));
            }
        },
        Expression::ClosureCreation(closure_creation) => match closure_creation {
            ClosureCreation::Function(function_closure_creation) => {
                controls.extend(find_control_flows_in_expression(
                    function_closure_creation.function,
                ));
            }
            ClosureCreation::Method(method_closure_creation) => {
                controls.extend(find_control_flows_in_expression(
                    method_closure_creation.object,
                ));
            }
            ClosureCreation::StaticMethod(static_method_closure_creation) => {
                controls.extend(find_control_flows_in_expression(
                    static_method_closure_creation.class,
                ));
                // No need to check method selector since it can only be Identifier or Variable
                // which don't contain control flow
            }
        },
        Expression::Instantiation(instantiation) => {
            controls.extend(find_control_flows_in_expression(instantiation.class));
            if let Some(argument_list) = &instantiation.argument_list {
                for argument in argument_list.arguments.iter() {
                    controls.extend(find_control_flows_in_expression(argument.value()));
                }
            }
        }
        _ => {}
    }

    controls
}
