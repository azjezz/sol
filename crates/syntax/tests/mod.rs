use bumpalo::Bump;

use sol_syntax::ast::ast::*;

use crate::utils::parse_expression;
use crate::utils::parse_function_param_hint;
use crate::utils::parse_function_return_hint;

mod utils;

#[test]
fn test_basic_literals() {
    let arena = Bump::new();

    // Integer
    let expr = parse_expression(&arena, "42;");
    assert!(matches!(expr, Expression::Literal(Literal::Integer(_))));

    // Float
    let expr = parse_expression(&arena, "3.14;");
    assert!(matches!(expr, Expression::Literal(Literal::Float(_))));

    // String
    let expr = parse_expression(&arena, "\"hello\";");
    assert!(matches!(expr, Expression::Literal(Literal::String(_))));

    // Boolean true
    let expr = parse_expression(&arena, "true;");
    assert!(matches!(expr, Expression::Literal(Literal::True(_))));

    // Boolean false
    let expr = parse_expression(&arena, "false;");
    assert!(matches!(expr, Expression::Literal(Literal::False(_))));

    // Null
    let expr = parse_expression(&arena, "null;");
    assert!(matches!(expr, Expression::Literal(Literal::Null(_))));
}

#[test]
fn test_variables() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "$variable;");
    assert!(matches!(expr, Expression::Variable(_)));
}

#[test]
fn test_binary_operations() {
    let arena = Bump::new();

    // Addition
    let expr = parse_expression(&arena, "1 + 2;");
    assert!(matches!(expr, Expression::Binary(_)));

    // Subtraction
    let expr = parse_expression(&arena, "5 - 3;");
    assert!(matches!(expr, Expression::Binary(_)));

    // Multiplication
    let expr = parse_expression(&arena, "3 * 4;");
    assert!(matches!(expr, Expression::Binary(_)));

    // Division
    let expr = parse_expression(&arena, "10 / 2;");
    assert!(matches!(expr, Expression::Binary(_)));
}

#[test]
fn test_unary_operations() {
    let arena = Bump::new();

    // Prefix increment
    let expr = parse_expression(&arena, "++$x;");
    assert!(matches!(expr, Expression::UnaryPrefix(_)));

    // Postfix increment
    let expr = parse_expression(&arena, "$x++;");
    assert!(matches!(expr, Expression::UnaryPostfix(_)));

    // Negation
    let expr = parse_expression(&arena, "-$x;");
    assert!(matches!(expr, Expression::UnaryPrefix(_)));

    // Logical not
    let expr = parse_expression(&arena, "!$x;");
    assert!(matches!(expr, Expression::UnaryPrefix(_)));
}

#[test]
fn test_assignments() {
    let arena = Bump::new();

    // Simple assignment
    let expr = parse_expression(&arena, "$x = 42;");
    assert!(matches!(expr, Expression::Assignment(_)));

    // Addition assignment
    let expr = parse_expression(&arena, "$x += 5;");
    assert!(matches!(expr, Expression::Assignment(_)));

    // Concatenation assignment
    let expr = parse_expression(&arena, "$str .= \"world\";");
    assert!(matches!(expr, Expression::Assignment(_)));
}

#[test]
fn test_function_calls() {
    let arena = Bump::new();

    // Function call without arguments
    let expr = parse_expression(&arena, "foo();");
    assert!(matches!(expr, Expression::Call(_)));

    // Function call with arguments
    let expr = parse_expression(&arena, "bar(1, 2, 3);");
    assert!(matches!(expr, Expression::Call(_)));
}

#[test]
fn test_method_calls() {
    let arena = Bump::new();

    // Method call
    let expr = parse_expression(&arena, "$obj->method();");
    if let Expression::Call(call) = expr {
        assert!(matches!(call, Call::Method(_)));
    } else {
        panic!("Expected method call");
    }

    // Null-safe method call
    let expr = parse_expression(&arena, "$obj?->method();");
    if let Expression::Call(call) = expr {
        assert!(matches!(call, Call::NullSafeMethod(_)));
    } else {
        panic!("Expected null-safe method call");
    }
}

#[test]
fn test_property_access() {
    let arena = Bump::new();

    // Property access
    let expr = parse_expression(&arena, "$obj->property;");
    if let Expression::Access(access) = expr {
        assert!(matches!(access, Access::Property(_)));
    } else {
        panic!("Expected property access");
    }

    // Null-safe property access
    let expr = parse_expression(&arena, "$obj?->property;");
    if let Expression::Access(access) = expr {
        assert!(matches!(access, Access::NullSafeProperty(_)));
    } else {
        panic!("Expected null-safe property access");
    }
}

#[test]
fn test_conditional_expression() {
    let arena = Bump::new();

    // Ternary with all parts
    let expr = parse_expression(&arena, "$a ? $b : $c;");
    assert!(matches!(expr, Expression::Conditional(_)));

    // Short ternary (Elvis operator)
    let expr = parse_expression(&arena, "$a ?: $b;");
    assert!(matches!(expr, Expression::Conditional(_)));
}

#[test]
fn test_instantiation() {
    let arena = Bump::new();

    // Without arguments
    let expr = parse_expression(&arena, "new Foo;");
    assert!(matches!(expr, Expression::Instantiation(_)));

    // With arguments
    let expr = parse_expression(&arena, "new Bar(1, 2, 3);");
    assert!(matches!(expr, Expression::Instantiation(_)));
}

#[test]
fn test_closure_creation() {
    let arena = Bump::new();

    // Function closure creation
    let expr = parse_expression(&arena, "foo(...);");
    assert!(matches!(expr, Expression::ClosureCreation(_)));

    // Method closure creation
    let expr = parse_expression(&arena, "$obj->method(...);");
    assert!(matches!(expr, Expression::ClosureCreation(_)));
}

#[test]
fn test_match_expression() {
    let arena = Bump::new();

    let expr = parse_expression(
        &arena,
        "match ($x) { 1 => \"one\", 2 => \"two\", default => \"other\" };",
    );
    assert!(matches!(expr, Expression::Match(_)));
}

#[test]
fn test_throw_expression() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "throw new Exception();");
    assert!(matches!(expr, Expression::Throw(_)));
}

#[test]
fn test_yield_expression() {
    let arena = Bump::new();

    // Yield value
    let expr = parse_expression(&arena, "yield $value;");
    assert!(matches!(expr, Expression::Yield(_)));

    // Yield key => value
    let expr = parse_expression(&arena, "yield $key => $value;");
    assert!(matches!(expr, Expression::Yield(_)));
}

#[test]
fn test_pipe_expression() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "$value |> transform;");
    assert!(matches!(expr, Expression::Pipe(_)));
}

#[test]
fn test_async_await() {
    let arena = Bump::new();

    // Async
    let expr = parse_expression(&arena, "async foo();");
    assert!(matches!(expr, Expression::Async(_)));

    // Await
    let expr = parse_expression(&arena, "await $promise;");
    assert!(matches!(expr, Expression::Await(_)));
}

#[test]
fn test_closure() {
    let arena = Bump::new();

    // Simple closure
    let expr = parse_expression(&arena, "function(int $x): int { return $x + 1; };");
    assert!(matches!(expr, Expression::Closure(_)));
}

#[test]
fn test_arrow_function() {
    let arena = Bump::new();

    // Arrow function
    let expr = parse_expression(&arena, "fn(int $x): int => $x + 1;");
    assert!(matches!(expr, Expression::ArrowFunction(_)));
}

#[test]
fn test_empty_vec() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 0);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_vec_with_literals() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[1, 2, 3];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 3);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_vec_with_trailing_comma() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[1, 2, 3,];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 3);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_vec_with_variables() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[$a, $b, $c];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 3);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_vec_with_expressions() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[1 + 2, 3 * 4, foo()];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 3);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_vec_with_spread() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[1, ...$arr, 3];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 3);
        // Second element should be variadic
        if let VecElement::Variadic(_) = vec_array.elements.get(1).unwrap() {
            // Expected
        } else {
            panic!("Expected variadic element");
        }
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_nested_vecs() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[vec[1, 2], vec[3, 4]];");
    if let Expression::Vec(outer_vec) = expr {
        assert_eq!(outer_vec.elements.len(), 2);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_vec_with_strings() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[\"hello\", \"world\"];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 2);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_empty_dict() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 0);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_dict_with_key_values() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[\"foo\" => 1, \"bar\" => 2];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 2);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_dict_with_trailing_comma() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[\"a\" => 1, \"b\" => 2,];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 2);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_dict_with_variable_keys() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[$key => $value];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 1);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_dict_with_integer_keys() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[0 => \"zero\", 1 => \"one\"];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 2);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_dict_with_expression_values() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[\"a\" => 1 + 2, \"b\" => foo()];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 2);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_dict_with_spread() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[\"a\" => 1, ...$other, \"b\" => 2];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 3);
        // Second element should be variadic
        if let DictElement::Variadic(_) = dict_array.elements.get(1).unwrap() {
            // Expected
        } else {
            panic!("Expected variadic element");
        }
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_nested_dicts() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[\"outer\" => dict[\"inner\" => 1]];");
    if let Expression::Dict(outer_dict) = expr {
        assert_eq!(outer_dict.elements.len(), 1);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_dict_with_complex_keys() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[foo() => 1, $a + $b => 2];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 2);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_vec_of_dicts() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[dict[\"a\" => 1], dict[\"b\" => 2]];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 2);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_dict_of_vecs() {
    let arena = Bump::new();

    let expr = parse_expression(
        &arena,
        "dict[\"nums\" => vec[1, 2, 3], \"strs\" => vec[\"a\", \"b\"]];",
    );
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 2);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_vec_with_tuples() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "vec[(1, 2), (3, 4)];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 2);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_dict_with_tuple_values() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "dict[\"pair1\" => (1, 2), \"pair2\" => (3, 4)];");
    if let Expression::Dict(dict_array) = expr {
        assert_eq!(dict_array.elements.len(), 2);
    } else {
        panic!("Expected dict array");
    }
}

#[test]
fn test_complex_nested_arrays() {
    let arena = Bump::new();

    // Very nested structure
    let expr = parse_expression(&arena, "vec[dict[\"data\" => vec[(1, 2), (3, 4)]]];");
    if let Expression::Vec(vec_array) = expr {
        assert_eq!(vec_array.elements.len(), 1);
    } else {
        panic!("Expected vec array");
    }
}

#[test]
fn test_vec_access() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "$arr[0];");
    assert!(matches!(expr, Expression::ArrayAccess(_)));
}

#[test]
fn test_dict_access() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "$dict[\"key\"];");
    assert!(matches!(expr, Expression::ArrayAccess(_)));
}

#[test]
fn test_chained_array_access() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "$arr[0][1];");
    if let Expression::ArrayAccess(access) = expr {
        // The array should also be an ArrayAccess
        assert!(matches!(*access.array, Expression::ArrayAccess(_)));
    } else {
        panic!("Expected array access");
    }
}

#[test]
fn test_array_append() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "$arr[];");
    assert!(matches!(expr, Expression::ArrayAppend(_)));
}

#[test]
fn test_simple_tuple() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "(1, 2);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 2);
    } else {
        panic!("Expected tuple expression, got {:?}", expr);
    }
}

#[test]
fn test_single_element_tuple() {
    let arena = Bump::new();

    // Single element tuple with trailing comma
    let expr = parse_expression(&arena, "(1,);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 1);
    } else {
        panic!("Expected tuple expression, got {:?}", expr);
    }
}

#[test]
fn test_tuple_with_trailing_comma() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "(1, 2, 3,);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 3);
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_tuple_vs_parenthesized() {
    let arena = Bump::new();

    // Parenthesized expression (no comma)
    let expr = parse_expression(&arena, "(1);");
    assert!(
        matches!(expr, Expression::Parenthesized(_)),
        "Expected parenthesized expression"
    );

    // Tuple (with comma)
    let expr = parse_expression(&arena, "(1,);");
    assert!(
        matches!(expr, Expression::Tuple(_)),
        "Expected tuple expression"
    );
}

#[test]
fn test_tuple_with_different_types() {
    let arena = Bump::new();

    // Mixed types in tuple
    let expr = parse_expression(&arena, "(123, \"hello\", true);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 3);
        // First should be a literal integer
        assert!(matches!(
            tuple.elements.get(0).unwrap(),
            Expression::Literal(_)
        ));
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_tuple_with_variables() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "($a, $b, $c);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 3);
        // All should be variables
        for element in tuple.elements.iter() {
            assert!(matches!(element, Expression::Variable(_)));
        }
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_tuple_with_expressions() {
    let arena = Bump::new();

    // Tuple with arithmetic expressions
    let expr = parse_expression(&arena, "(1 + 2, 3 * 4);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 2);
        // Both should be binary expressions
        assert!(matches!(
            tuple.elements.get(0).unwrap(),
            Expression::Binary(_)
        ));
        assert!(matches!(
            tuple.elements.get(1).unwrap(),
            Expression::Binary(_)
        ));
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_tuple_with_function_calls() {
    let arena = Bump::new();

    let expr = parse_expression(&arena, "(foo(), bar($x));");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 2);
        // Both should be calls
        assert!(matches!(
            tuple.elements.get(0).unwrap(),
            Expression::Call(_)
        ));
        assert!(matches!(
            tuple.elements.get(1).unwrap(),
            Expression::Call(_)
        ));
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_nested_tuples() {
    let arena = Bump::new();

    // Tuple containing another tuple
    let expr = parse_expression(&arena, "((1, 2), 3);");
    if let Expression::Tuple(outer_tuple) = expr {
        assert_eq!(outer_tuple.elements.len(), 2);
        // First element should be a tuple
        assert!(matches!(
            outer_tuple.elements.get(0).unwrap(),
            Expression::Tuple(_)
        ));
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_tuple_with_arrays() {
    let arena = Bump::new();

    // Tuple containing vec arrays
    let expr = parse_expression(&arena, "(vec[1, 2], vec[3, 4]);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 2);
        // Both should be vec arrays
        assert!(matches!(tuple.elements.get(0).unwrap(), Expression::Vec(_)));
        assert!(matches!(tuple.elements.get(1).unwrap(), Expression::Vec(_)));
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_large_tuple() {
    let arena = Bump::new();

    // Tuple with many elements
    let expr = parse_expression(&arena, "(1, 2, 3, 4, 5, 6, 7, 8, 9, 10);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 10);
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_tuple_in_assignment() {
    let arena = Bump::new();

    // Tuple on the right side of assignment
    let expr = parse_expression(&arena, "$x = (1, 2, 3);");
    if let Expression::Assignment(assignment) = expr {
        assert!(matches!(*assignment.rhs, Expression::Tuple(_)));
    } else {
        panic!("Expected assignment expression");
    }
}

#[test]
fn test_tuple_with_conditional() {
    let arena = Bump::new();

    // Tuple with ternary expressions
    let expr = parse_expression(&arena, "($a ? 1 : 2, $b ? 3 : 4);");
    if let Expression::Tuple(tuple) = expr {
        assert_eq!(tuple.elements.len(), 2);
        assert!(matches!(
            tuple.elements.get(0).unwrap(),
            Expression::Conditional(_)
        ));
        assert!(matches!(
            tuple.elements.get(1).unwrap(),
            Expression::Conditional(_)
        ));
    } else {
        panic!("Expected tuple expression");
    }
}

#[test]
fn test_tuple_as_function_argument() {
    let arena = Bump::new();

    // Tuple passed as function argument
    let expr = parse_expression(&arena, "foo((1, 2, 3));");
    if let Expression::Call(call) = expr {
        match call {
            sol_syntax::ast::ast::Call::Function(func_call) => {
                assert_eq!(func_call.argument_list.arguments.len(), 1);
            }
            _ => panic!("Expected function call"),
        }
    } else {
        panic!("Expected call expression");
    }
}

#[test]
fn test_empty_parentheses_in_call() {
    let arena = Bump::new();

    // Empty parentheses in a function call
    let expr = parse_expression(&arena, "foo();");
    // This should parse as a function call, not a tuple
    assert!(
        matches!(expr, Expression::Call(_)),
        "Expected call expression for foo()"
    );
}

#[test]
fn test_simple_generic() {
    let arena = Bump::new();

    let hint = parse_function_param_hint(&arena, "function test(Box<int> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        assert!(generic.type_arguments.is_some());
        let args = generic.type_arguments.as_ref().unwrap();
        assert_eq!(args.hints.len(), 1);
        assert!(matches!(args.hints.first().unwrap(), TypeHint::Int(_)));
    } else {
        panic!("Expected generic identifier");
    }
}

#[test]
fn test_multiple_type_arguments() {
    let arena = Bump::new();

    let hint = parse_function_param_hint(&arena, "function test(Map<string, int> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        let args = generic.type_arguments.as_ref().unwrap();
        assert_eq!(args.hints.len(), 2);
    } else {
        panic!("Expected generic identifier");
    }
}

#[test]
fn test_nested_generics() {
    let arena = Bump::new();

    // vec of vecs
    let hint = parse_function_param_hint(&arena, "function test(vec<vec<int>> $x): void {}");
    if let TypeHint::Vec(_, args) = hint {
        assert_eq!(args.hints.len(), 1);
        assert!(matches!(args.hints.first().unwrap(), TypeHint::Vec(_, _)));
    } else {
        panic!("Expected vec type");
    }

    // Nested generic identifiers
    let hint = parse_function_param_hint(&arena, "function test(Foo<Bar<Baz<int>>> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        assert!(generic.type_arguments.is_some());
        let first_arg = generic
            .type_arguments
            .as_ref()
            .unwrap()
            .hints
            .first()
            .unwrap();
        if let TypeHint::Identifier(inner) = first_arg {
            assert!(inner.type_arguments.is_some());
        } else {
            panic!("Expected nested generic");
        }
    } else {
        panic!("Expected generic identifier");
    }
}

#[test]
fn test_generic_with_complex_types() {
    let arena = Bump::new();

    // Generic with union type argument
    let hint = parse_function_param_hint(&arena, "function test(Option<int | string> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        let args = generic.type_arguments.as_ref().unwrap();
        assert!(matches!(args.hints.first().unwrap(), TypeHint::Union(_)));
    } else {
        panic!("Expected generic identifier");
    }

    // Generic with function type argument
    let hint = parse_function_param_hint(
        &arena,
        "function test(Callback<(fn(int): void)> $x): void {}",
    );
    if let TypeHint::Identifier(generic) = hint {
        let args = generic.type_arguments.as_ref().unwrap();
        assert!(matches!(
            args.hints.first().unwrap(),
            TypeHint::Function { .. }
        ));
    } else {
        panic!("Expected generic identifier");
    }

    // Generic with tuple type argument
    let hint = parse_function_param_hint(&arena, "function test(Pair<(int, string)> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        let args = generic.type_arguments.as_ref().unwrap();
        assert!(matches!(
            args.hints.first().unwrap(),
            TypeHint::Tuple { .. }
        ));
    } else {
        panic!("Expected generic identifier");
    }
}

#[test]
fn test_qualified_generic_names() {
    let arena = Bump::new();

    // Qualified name with generics
    let hint = parse_function_param_hint(&arena, "function test(Foo\\Bar<int> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        assert!(generic.type_arguments.is_some());
    } else {
        panic!("Expected generic identifier");
    }

    // Fully qualified name with generics
    let hint = parse_function_param_hint(&arena, "function test(\\Foo\\Bar<string> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        assert!(generic.type_arguments.is_some());
    } else {
        panic!("Expected generic identifier");
    }
}

#[test]
fn test_multiple_generics_in_union() {
    let arena = Bump::new();

    let hint = parse_function_param_hint(
        &arena,
        "function test(Option<int> | Result<string, Error> $x): void {}",
    );
    if let TypeHint::Union(hints) = hint {
        assert_eq!(hints.len(), 2);
        assert!(matches!(hints[0], TypeHint::Identifier(_)));
        assert!(matches!(hints[1], TypeHint::Identifier(_)));
    } else {
        panic!("Expected union of generics");
    }
}

#[test]
fn test_generic_vec_and_dict() {
    let arena = Bump::new();

    // vec is built-in generic
    let hint = parse_function_param_hint(&arena, "function test(vec<Foo<int>> $x): void {}");
    if let TypeHint::Vec(_, args) = hint {
        assert_eq!(args.hints.len(), 1);
        assert!(matches!(
            args.hints.first().unwrap(),
            TypeHint::Identifier(_)
        ));
    } else {
        panic!("Expected vec type");
    }

    // dict is built-in generic
    let hint = parse_function_param_hint(
        &arena,
        "function test(dict<string, Option<int>> $x): void {}",
    );
    if let TypeHint::Dict(_, args) = hint {
        assert_eq!(args.hints.len(), 2);
        assert!(matches!(
            args.hints.get(1).unwrap(),
            TypeHint::Identifier(_)
        ));
    } else {
        panic!("Expected dict type");
    }
}

#[test]
fn test_complex_nested_generics() {
    let arena = Bump::new();

    // Very complex nested generics
    let hint = parse_function_param_hint(
        &arena,
        "function test(Map<string, vec<Result<int, Error>>> $x): void {}",
    );
    if let TypeHint::Identifier(generic) = hint {
        let args = generic.type_arguments.as_ref().unwrap();
        assert_eq!(args.hints.len(), 2);
        // Second argument should be vec<Result<int, Error>>
        if let TypeHint::Vec(_, vec_args) = args.hints.get(1).unwrap() {
            // vec should contain Result<int, Error>
            assert!(matches!(
                vec_args.hints.first().unwrap(),
                TypeHint::Identifier(_)
            ));
        } else {
            panic!("Expected vec type in second argument");
        }
    } else {
        panic!("Expected generic Map");
    }
}

#[test]
fn test_generic_with_primitives_and_identifiers() {
    let arena = Bump::new();

    // Mix of primitive and identifier type arguments
    let hint = parse_function_param_hint(
        &arena,
        "function test(Container<int, string, Foo> $x): void {}",
    );
    if let TypeHint::Identifier(generic) = hint {
        let args = generic.type_arguments.as_ref().unwrap();
        assert_eq!(args.hints.len(), 3);
        assert!(matches!(args.hints.get(0).unwrap(), TypeHint::Int(_)));
        assert!(matches!(args.hints.get(1).unwrap(), TypeHint::String(_)));
        assert!(matches!(
            args.hints.get(2).unwrap(),
            TypeHint::Identifier(_)
        ));
    } else {
        panic!("Expected generic identifier");
    }
}

#[test]
fn test_parse_primitive_types() {
    let arena = Bump::new();

    // Test basic primitive types as parameter types
    let cases = vec![
        ("int", "Int"),
        ("uint", "Uint"),
        ("float", "Float"),
        ("string", "String"),
        ("char", "Char"),
        ("bool", "Bool"),
        ("void", "Void"),
        ("never", "Never"),
        ("mixed", "Mixed"),
        ("null", "Null"),
    ];

    for (type_name, expected_variant) in cases {
        let code = format!("function test({} $x): void {{}}", type_name);
        let hint = parse_function_param_hint(&arena, &code);

        let variant_name = match hint {
            TypeHint::Int(_) => "Int",
            TypeHint::Uint(_) => "Uint",
            TypeHint::Float(_) => "Float",
            TypeHint::String(_) => "String",
            TypeHint::Char(_) => "Char",
            TypeHint::Bool(_) => "Bool",
            TypeHint::Void(_) => "Void",
            TypeHint::Never(_) => "Never",
            TypeHint::Mixed(_) => "Mixed",
            TypeHint::Null(_) => "Null",
            _ => "Other",
        };

        assert_eq!(
            variant_name, expected_variant,
            "Expected {}, got {} for type '{}'",
            expected_variant, variant_name, type_name
        );
    }
}

#[test]
#[ignore = "self and static are modifiers in parameter position, not type hints"]
fn test_parse_special_keywords() {
    let arena = Bump::new();

    // self and static in parameter position are parsed as modifiers, not type hints
    // They work as type hints in return positions or property types

    // Test self
    let hint = parse_function_param_hint(&arena, "function test(self $x): void {}");
    assert!(matches!(hint, TypeHint::Self_(_)));

    // Test static
    let hint = parse_function_param_hint(&arena, "function test(static $x): void {}");
    assert!(matches!(hint, TypeHint::Static(_)));
}

#[test]
fn test_parse_identifier_types() {
    let arena = Bump::new();

    // Simple identifier
    let hint = parse_function_param_hint(&arena, "function test(Foo $x): void {}");
    assert!(matches!(hint, TypeHint::Identifier(_)));

    // Qualified identifier
    let hint = parse_function_param_hint(&arena, "function test(Foo\\Bar $x): void {}");
    assert!(matches!(hint, TypeHint::Identifier(_)));

    // Fully qualified identifier
    let hint = parse_function_param_hint(&arena, "function test(\\Foo\\Bar $x): void {}");
    assert!(matches!(hint, TypeHint::Identifier(_)));
}

#[test]
fn test_parse_generic_types() {
    let arena = Bump::new();

    // Generic with one type argument
    let hint = parse_function_param_hint(&arena, "function test(Foo<int> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        assert!(generic.type_arguments.is_some());
        let args = generic.type_arguments.as_ref().unwrap();
        assert_eq!(args.hints.len(), 1);
    } else {
        panic!("Expected Identifier with type arguments");
    }

    // Generic with multiple type arguments
    let hint = parse_function_param_hint(&arena, "function test(Map<string, int> $x): void {}");
    if let TypeHint::Identifier(generic) = hint {
        assert!(generic.type_arguments.is_some());
        let args = generic.type_arguments.as_ref().unwrap();
        assert_eq!(args.hints.len(), 2);
    } else {
        panic!("Expected Identifier with type arguments");
    }
}

#[test]
fn test_parse_vec_and_dict_types() {
    let arena = Bump::new();

    // vec with one type argument
    let hint = parse_function_param_hint(&arena, "function test(vec<int> $x): void {}");
    assert!(matches!(hint, TypeHint::Vec(_, _)));

    // dict with two type arguments
    let hint = parse_function_param_hint(&arena, "function test(dict<string, int> $x): void {}");
    assert!(matches!(hint, TypeHint::Dict(_, _)));
}

#[test]
fn test_parse_union_types() {
    let arena = Bump::new();

    // Simple union
    let hint = parse_function_param_hint(&arena, "function test(int | string $x): void {}");
    if let TypeHint::Union(hints) = hint {
        assert_eq!(hints.len(), 2);
    } else {
        panic!("Expected Union type, got {:?}", hint);
    }

    // Union with multiple types (right-associative, creates nested union)
    let hint = parse_function_param_hint(&arena, "function test(int | string | bool $x): void {}");
    if let TypeHint::Union(hints) = hint {
        // Right-associative: int | (string | bool)
        assert_eq!(hints.len(), 2);
        // Second element should be another union
        assert!(matches!(hints.get(1).unwrap(), TypeHint::Union(_)));
    } else {
        panic!("Expected Union type");
    }

    // Union with null
    let hint = parse_function_param_hint(&arena, "function test(int | null $x): void {}");
    if let TypeHint::Union(hints) = hint {
        assert_eq!(hints.len(), 2);
    } else {
        panic!("Expected Union type");
    }
}

#[test]
fn test_parse_intersection_types() {
    let arena = Bump::new();

    // Simple intersection
    let hint = parse_function_param_hint(&arena, "function test(Foo & Bar $x): void {}");
    if let TypeHint::Intersection(hints) = hint {
        assert_eq!(hints.len(), 2);
    } else {
        panic!("Expected Intersection type");
    }

    // Intersection with multiple types (right-associative, creates nested intersection)
    let hint = parse_function_param_hint(&arena, "function test(A & B & C $x): void {}");
    if let TypeHint::Intersection(hints) = hint {
        // Right-associative: A & (B & C)
        assert_eq!(hints.len(), 2);
        // Second element should be another intersection
        assert!(matches!(hints.get(1).unwrap(), TypeHint::Intersection(_)));
    } else {
        panic!("Expected Intersection type");
    }
}

#[test]
fn test_parse_tuple_types() {
    let arena = Bump::new();

    // Tuple types require trailing comma or parser treats `(int, string)` as parenthesized
    // This matches expression tuple syntax where (expr,) is tuple but (expr) is parenthesized

    // Single element tuple
    let hint = parse_function_param_hint(&arena, "function test((int,) $x): void {}");
    if let TypeHint::Tuple { hints, .. } = hint {
        assert_eq!(hints.len(), 1);
    } else {
        panic!("Expected Tuple type");
    }

    // Tuple with trailing comma
    let hint = parse_function_param_hint(&arena, "function test((int, string,) $x): void {}");
    if let TypeHint::Tuple { hints, .. } = hint {
        assert_eq!(hints.len(), 2);
    } else {
        panic!("Expected Tuple type");
    }
}

#[test]
fn test_parse_function_types() {
    let arena = Bump::new();

    // Simple function type
    let hint = parse_function_param_hint(&arena, "function test((fn(): void) $x): void {}");
    if let TypeHint::Function {
        parameters,
        return_type,
        ..
    } = hint
    {
        assert_eq!(parameters.len(), 0);
        assert!(matches!(*return_type, TypeHint::Void(_)));
    } else {
        panic!("Expected Function type, got {:?}", hint);
    }

    // Function with parameters
    let hint =
        parse_function_param_hint(&arena, "function test((fn(int, string): bool) $x): void {}");
    if let TypeHint::Function {
        parameters,
        return_type,
        ..
    } = hint
    {
        assert_eq!(parameters.len(), 2);
        assert!(matches!(*return_type, TypeHint::Bool(_)));
    } else {
        panic!("Expected Function type");
    }
}

#[test]
fn test_parse_parenthesized_types() {
    let arena = Bump::new();

    // Parenthesized simple type
    let hint = parse_function_return_hint(&arena, "function test(): (int) {}");
    if let TypeHint::Parenthesized { hint: inner, .. } = hint {
        assert!(matches!(*inner, TypeHint::Int(_)));
    } else {
        panic!("Expected Parenthesized type, got {:?}", hint);
    }

    // Parenthesized union type
    let hint = parse_function_return_hint(&arena, "function test(): (int | string) {}");
    if let TypeHint::Parenthesized { hint: inner, .. } = hint {
        assert!(matches!(*inner, TypeHint::Union(_)));
    } else {
        panic!("Expected Parenthesized type");
    }
}

#[test]
fn test_parse_complex_nested_types() {
    let arena = Bump::new();

    // Union of generics
    let hint = parse_function_return_hint(&arena, "function test(): Result<int, Error> | null {}");
    assert!(matches!(hint, TypeHint::Union(_)));

    // Intersection with generics
    let hint =
        parse_function_param_hint(&arena, "function test(Foo<int> & Bar<string> $x): void {}");
    assert!(matches!(hint, TypeHint::Intersection(_)));

    // Function returning a union
    let hint = parse_function_param_hint(
        &arena,
        "function test((fn(int): string | null) $x): void {}",
    );
    if let TypeHint::Function { return_type, .. } = hint {
        assert!(matches!(*return_type, TypeHint::Union(_)));
    } else {
        panic!("Expected Function type");
    }

    // vec of tuples
    let hint = parse_function_param_hint(&arena, "function test(vec<(int, string)> $x): void {}");
    if let TypeHint::Vec(_, type_args) = hint {
        assert_eq!(type_args.hints.len(), 1);
        assert!(matches!(
            type_args.hints.first().unwrap(),
            TypeHint::Tuple { .. }
        ));
    } else {
        panic!("Expected vec type");
    }

    // dict with complex types
    let hint =
        parse_function_param_hint(&arena, "function test(dict<string, vec<int>> $x): void {}");
    if let TypeHint::Dict(_, type_args) = hint {
        assert_eq!(type_args.hints.len(), 2);
    } else {
        panic!("Expected dict type");
    }
}
