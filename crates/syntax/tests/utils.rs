use std::borrow::Cow;

use bumpalo::Bump;

use sol_source::Source;
use sol_syntax::ast::Program;
use sol_syntax::ast::ast::*;
use sol_syntax::parser::parse_source;

/// Parse a complete Sol program from source code
pub fn parse<'arena>(arena: &'arena Bump, code: &str) -> &'arena Program<'arena> {
    let source = Source::new(
        Cow::Borrowed("test.sol"),
        None,
        Cow::Owned(code.to_string()),
    );
    let (program, error) = parse_source(arena, &source);

    if let Some(err) = error {
        panic!("Parse error: {:?}", err);
    }

    program
}

/// Helper to parse a function and extract its first parameter's type hint
pub fn parse_function_param_hint<'arena>(
    arena: &'arena Bump,
    code: &str,
) -> &'arena TypeHint<'arena> {
    let program = parse(arena, code);

    // Get first statement
    let stmt = program
        .statements
        .first()
        .expect("Expected at least one statement");

    // It should be a function
    if let Statement::Function(func) = stmt {
        // Get first parameter
        let param = func
            .parameter_list
            .parameters
            .first()
            .expect("Expected at least one parameter");

        // Return its type hint
        &param.hint
    } else {
        panic!("Expected function statement, got {:?}", stmt);
    }
}

/// Helper to parse a function and extract its return type hint
pub fn parse_function_return_hint<'arena>(
    arena: &'arena Bump,
    code: &str,
) -> &'arena TypeHint<'arena> {
    let program = parse(arena, code);

    let stmt = program
        .statements
        .first()
        .expect("Expected at least one statement");

    if let Statement::Function(func) = stmt {
        &func.return_type_hint.hint
    } else {
        panic!("Expected function statement");
    }
}

/// Helper to parse an expression statement and extract the expression
pub fn parse_expression<'arena>(arena: &'arena Bump, code: &str) -> &'arena Expression<'arena> {
    let program = parse(arena, code);

    let stmt = program
        .statements
        .first()
        .expect("Expected at least one statement");

    if let Statement::Expression(expr_stmt) = stmt {
        expr_stmt.expression
    } else {
        panic!("Expected expression statement, got {:?}", stmt);
    }
}
