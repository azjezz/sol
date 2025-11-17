#![allow(unused_variables)]

use crate::ast::Program;
use crate::ast::ast::*;

macro_rules! define_walk_body {
    ($walker:ident, $context:ident, $var_name:ident, $code:block) => {
        paste::paste! {
            $walker.[<walk_in_ $var_name>]($var_name, $context);
            $code
            $walker.[<walk_out_ $var_name>]($var_name, $context);
        }
    };
}

/// Helper macro to generate trait methods for the mutable walker.
macro_rules! gen_mut_trait_methods {
    // This arm matches nodes that have an arena lifetime.
    ('arena, $node_type:ty, $var_name:ident, $walker:ident, $context:ident, $ast:lifetime, $arena:lifetime, $code:block) => {
        paste::paste! {
            #[inline]
            fn [<walk_in_ $var_name>](&mut self, $var_name: & $ast $node_type<$arena>, context: &mut C) {}
            #[inline]
            fn [<walk_ $var_name>](&mut self, $var_name: & $ast $node_type<$arena>, $context: &mut C) {
                let $walker = self;
                define_walk_body!($walker, $context, $var_name, $code);
            }
            #[inline]
            fn [<walk_out_ $var_name>](&mut self, $var_name: & $ast $node_type<$arena>, context: &mut C) {}
        }
    };
    // This arm matches simple/copy nodes that DO NOT have an arena lifetime.
    (_, $node_type:ty, $var_name:ident, $walker:ident, $context:ident, $ast:lifetime, $arena:lifetime, $code:block) => {
        paste::paste! {
            #[inline]
            fn [<walk_in_ $var_name>](&mut self, $var_name: & $ast $node_type, context: &mut C) {}
            #[inline]
            fn [<walk_ $var_name>](&mut self, $var_name: & $ast $node_type, $context: &mut C) {
                let $walker = self;
                define_walk_body!($walker, $context, $var_name, $code);
            }
            #[inline]
            fn [<walk_out_ $var_name>](&mut self, $var_name: & $ast $node_type, context: &mut C) {}
        }
    };
}

/// Helper macro to generate trait methods for the immutable walker.
macro_rules! gen_const_trait_methods {
    // This arm matches nodes that have an arena lifetime.
    ('arena, $node_type:ty, $var_name:ident, $walker:ident, $context:ident, $ast:lifetime, $arena:lifetime, $code:block) => {
        paste::paste! {
            #[inline]
            fn [<walk_in_ $var_name>](&self, $var_name: & $ast $node_type<$arena>, context: &mut C) {}
            #[inline]
            fn [<walk_ $var_name>](&self, $var_name: & $ast $node_type<$arena>, $context: &mut C) {
                let $walker = self;
                define_walk_body!($walker, $context, $var_name, $code);
            }
            #[inline]
            fn [<walk_out_ $var_name>](&self, $var_name: & $ast $node_type<$arena>, context: &mut C) {}
        }
    };
    // This arm matches simple/copy nodes that DO NOT have an arena lifetime.
    (_, $node_type:ty, $var_name:ident, $walker:ident, $context:ident, $ast:lifetime, $arena:lifetime, $code:block) => {
        paste::paste! {
            #[inline]
            fn [<walk_in_ $var_name>](&self, $var_name: & $ast $node_type, context: &mut C) {}
            #[inline]
            fn [<walk_ $var_name>](&self, $var_name: & $ast $node_type, $context: &mut C) {
                let $walker = self;
                define_walk_body!($walker, $context, $var_name, $code);
            }
            #[inline]
            fn [<walk_out_ $var_name>](&self, $var_name: & $ast $node_type, context: &mut C) {}
        }
    };
}

/// Helper macro to generate standalone walk functions.
macro_rules! gen_standalone_funcs {
    // This arm matches nodes that have an arena lifetime.
    ('arena, $node_type:ty, $var_name:ident, $walker:ident, $context:ident, $ast:lifetime, $arena:lifetime, $code:block) => {
        paste::paste! {
            #[inline]
            pub fn [<walk_ $var_name _mut>]<$ast, $arena, W, C>($walker: &mut W, $var_name: & $ast $node_type<$arena>, $context: &mut C)
                where W: ?Sized + MutWalker<$ast, $arena, C>
            {
                define_walk_body!($walker, $context, $var_name, $code);
            }

            #[inline]
            pub fn [<walk_ $var_name>]<$ast, $arena, W, C>($walker: &W, $var_name: & $ast $node_type<$arena>, $context: &mut C)
                where W: ?Sized + Walker<$ast, $arena, C>
            {
                define_walk_body!($walker, $context, $var_name, $code);
            }
        }
    };
    // This arm matches simple/copy nodes that DO NOT have an arena lifetime.
    (_, $node_type:ty, $var_name:ident, $walker:ident, $context:ident, $ast:lifetime, $arena:lifetime, $code:block) => {
        paste::paste! {
            #[inline]
            pub fn [<walk_ $var_name _mut>]<$ast, $arena, W, C>($walker: &mut W, $var_name: & $ast $node_type, $context: &mut C)
                where W: ?Sized + MutWalker<$ast, $arena, C>
            {
                define_walk_body!($walker, $context, $var_name, $code);
            }

            #[inline]
            pub fn [<walk_ $var_name>]<$ast, $arena, W, C>($walker: &W, $var_name: & $ast $node_type, $context: &mut C)
                where W: ?Sized + Walker<$ast, $arena, C>
            {
                define_walk_body!($walker, $context, $var_name, $code);
            }
        }
    };
}

/// Macro for generating a walker trait and associated functions for traversing an AST.
macro_rules! generate_ast_walker {
    (
        using($walker:ident, $context:ident, $ast:lifetime, $arena:lifetime):
        $(
            $prefix:tt $node_type:ty as $var_name:ident => $code:block
        )*
    ) => {
        /// A trait that defines a mutable walker to traverse AST nodes.
        pub trait MutWalker<$ast, $arena, C>: Sync + Send {
            $(
                gen_mut_trait_methods!($prefix, $node_type, $var_name, $walker, $context, $ast, $arena, $code);
            )*
        }

        /// A trait that defines an immutable walker to traverse AST nodes.
        pub trait Walker<$ast, $arena, C>: Sync + Send {
            $(
                gen_const_trait_methods!($prefix, $node_type, $var_name, $walker, $context, $ast, $arena, $code);
            )*
        }

        $(
            gen_standalone_funcs!($prefix, $node_type, $var_name, $walker, $context, $ast, $arena, $code);
        )*
    }
}

generate_ast_walker! {
    using(walker, context, 'ast, 'arena):

    'arena Program as program => {
        for statement in program.statements.iter() {
            walker.walk_statement(statement, context);
        }
    }

    'arena Statement as statement => {
        match &statement {
            Statement::Namespace(namespace) => walker.walk_namespace(namespace, context),
            Statement::Use(r#use) => walker.walk_use(r#use, context),
            Statement::Class(class) => walker.walk_class(class, context),
            Statement::Interface(interface) => walker.walk_interface(interface, context),
            Statement::Enum(r#enum) => walker.walk_enum(r#enum, context),
            Statement::Block(block) => walker.walk_block(block, context),
            Statement::Constant(constant) => walker.walk_constant(constant, context),
            Statement::Function(function) => walker.walk_function(function, context),
            Statement::Try(r#try) => walker.walk_try(r#try, context),
            Statement::Foreach(foreach) => walker.walk_foreach(foreach, context),
            Statement::For(r#for) => walker.walk_for(r#for, context),
            Statement::While(r#while) => walker.walk_while(r#while, context),
            Statement::DoWhile(do_while) => walker.walk_do_while(do_while, context),
            Statement::Continue(r#continue) => walker.walk_continue(r#continue, context),
            Statement::Break(r#break) => walker.walk_break(r#break, context),
            Statement::If(r#if) => walker.walk_if(r#if, context),
            Statement::Return(r#return) => walker.walk_return(r#return, context),
            Statement::Defer(defer) => walker.walk_defer(defer, context),
            Statement::Spawn(spawn) => walker.walk_spawn(spawn, context),
            Statement::Expression(expression) => walker.walk_statement_expression(expression, context),
            Statement::Noop(_) => {
                // Do nothing by default
            },
        }
    }

    'arena Namespace as namespace => {
        walker.walk_keyword(&namespace.namespace, context);
        if let Some(name) = &namespace.name {
            walker.walk_identifier(name, context);
        }

        walker.walk_namespace_body(&namespace.body, context);
    }

    'arena NamespaceBody as namespace_body => {
        match namespace_body {
            NamespaceBody::Implicit(namespace_implicit_body) => walker.walk_namespace_implicit_body(namespace_implicit_body, context),
            NamespaceBody::BraceDelimited(block) => walker.walk_block(block, context),
        }
    }

    'arena NamespaceImplicitBody as namespace_implicit_body => {
        for statement in namespace_implicit_body.statements.iter() {
            walker.walk_statement(statement, context);
        }
    }

    'arena Use as r#use => {
        walker.walk_keyword(&r#use.r#use, context);

        walker.walk_use_items(&r#use.items, context);
    }

    'arena UseItems as use_items => {
        match use_items {
            UseItems::Sequence(use_item_sequence) => {
                walker.walk_use_item_sequence(use_item_sequence, context);
            }
            UseItems::TypedSequence(typed_use_item_sequence) => {
                walker.walk_typed_use_item_sequence(typed_use_item_sequence, context);
            }
            UseItems::TypedList(typed_use_item_list) => {
                walker.walk_typed_use_item_list(typed_use_item_list, context);
            }
            UseItems::MixedList(mixed_use_item_list) => {
                walker.walk_mixed_use_item_list(mixed_use_item_list, context);
            }
        }
    }

    'arena UseItemSequence as use_item_sequence => {
        for use_item in use_item_sequence.items.iter() {
            walker.walk_use_item(use_item, context);
        }
    }

    'arena UseItem as use_item => {
        walker.walk_identifier(&use_item.name, context);

        if let Some(alias) = &use_item.alias {
            walker.walk_use_item_alias(alias, context);
        }
    }

    'arena UseItemAlias as use_item_alias => {
        walker.walk_keyword(&use_item_alias.r#as, context);
        walker.walk_local_identifier(&use_item_alias.identifier, context);
    }

    'arena TypedUseItemSequence as typed_use_item_sequence => {
        walker.walk_use_type(&typed_use_item_sequence.r#type, context);

        for use_item in typed_use_item_sequence.items.iter() {
            walker.walk_use_item(use_item, context);
        }
    }

    'arena UseType as use_type => {
        match &use_type {
            UseType::Function(keyword) => walker.walk_keyword(keyword, context),
            UseType::Const(keyword) => walker.walk_keyword(keyword, context),
        }
    }

    'arena TypedUseItemList as typed_use_item_list => {
        walker.walk_use_type(&typed_use_item_list.r#type, context);
        walker.walk_identifier(&typed_use_item_list.namespace, context);

        for use_item in typed_use_item_list.items.iter() {
            walker.walk_use_item(use_item, context);
        }
    }

    'arena MixedUseItemList as mixed_use_item_list => {
        walker.walk_identifier(&mixed_use_item_list.namespace, context);

        for maybe_typed_use_item in mixed_use_item_list.items.iter() {
            walker.walk_maybe_typed_use_item(maybe_typed_use_item, context);
        }
    }

    'arena MaybeTypedUseItem as maybe_typed_use_item => {
        if let Some(use_type) = &maybe_typed_use_item.r#type {
            walker.walk_use_type(use_type, context);
        }

        walker.walk_use_item(&maybe_typed_use_item.item, context);
    }

    'arena AttributeList as attribute_list => {
        for attribute in attribute_list.attributes.iter() {
            walker.walk_attribute(attribute, context);
        }
    }

    'arena Attribute as attribute => {
        walker.walk_identifier(&attribute.name, context);

        if let Some(argument_list) = &attribute.argument_list {
            walker.walk_argument_list(argument_list, context);
        }
    }

    'arena ArgumentList as argument_list => {
        for argument in argument_list.arguments.iter() {
            walker.walk_argument(argument, context);
        }
    }

    'arena Argument as argument => {
        match &argument {
            Argument::Positional(positional_argument) => {
                walker.walk_positional_argument(positional_argument, context);
            }
            Argument::Named(named_argument) => {
                walker.walk_named_argument(named_argument, context);
            }
        }
    }

    'arena PositionalArgument as positional_argument => {
        walker.walk_expression(&positional_argument.value, context);
    }

    'arena NamedArgument as named_argument => {
        walker.walk_local_identifier(&named_argument.name, context);
        walker.walk_expression(&named_argument.value, context);
    }

    'arena Modifier as modifier => {
        walker.walk_keyword(modifier.get_keyword(), context);
    }

    'arena Extends as extends => {
        walker.walk_keyword(&extends.extends, context);

        for ty in extends.types.iter() {
            walker.walk_identifier(ty, context);
        }
    }

    'arena Implements as implements => {
        walker.walk_keyword(&implements.implements, context);

        for ty in implements.types.iter() {
            walker.walk_identifier(ty, context);
        }
    }

    'arena Class as class => {
        for attribute_list in class.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        for modifier in class.modifiers.iter() {
            walker.walk_modifier(modifier, context);
        }

        walker.walk_keyword(&class.class, context);
        walker.walk_local_identifier(&class.name, context);
        if let Some(extends) = &class.extends {
            walker.walk_extends(extends, context);
        }

        if let Some(implements) = &class.implements {
            walker.walk_implements(implements, context);
        }

        for class_member in class.members.iter() {
            walker.walk_class_like_member(class_member, context);
        }
    }

    'arena Interface as interface => {
        for attribute_list in interface.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        walker.walk_keyword(&interface.interface, context);
        walker.walk_local_identifier(&interface.name, context);

        if let Some(extends) = &interface.extends {
            walker.walk_extends(extends, context);
        }

        for class_member in interface.members.iter() {
            walker.walk_class_like_member(class_member, context);
        }
    }


    'arena Enum as r#enum => {
        for attribute_list in r#enum.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        walker.walk_keyword(&r#enum.r#enum, context);
        walker.walk_local_identifier(&r#enum.name, context);

        if let Some(backing_type_hint) = &r#enum.backing_type_hint {
            walker.walk_enum_backing_type_hint(backing_type_hint, context);
        }

        if let Some(implements) = &r#enum.implements {
            walker.walk_implements(implements, context);
        }

        for class_member in r#enum.members.iter() {
            walker.walk_class_like_member(class_member, context);
        }
    }

    'arena EnumBackingTypeHint as enum_backing_type_hint => {
        walker.walk_hint(&enum_backing_type_hint.hint, context);
    }

    'arena ClassLikeMember as class_like_member => {
        match class_like_member {
            ClassLikeMember::Constant(class_like_constant) => {
                walker.walk_class_like_constant(class_like_constant, context);
            }
            ClassLikeMember::Property(property) => {
                walker.walk_property(property, context);
            }
            ClassLikeMember::EnumCase(enum_case) => {
                walker.walk_enum_case(enum_case, context);
            }
            ClassLikeMember::Method(method) => {
                walker.walk_method(method, context);
            }
        }
    }

    'arena ClassLikeConstant as class_like_constant => {
        for attribute_list in class_like_constant.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        for modifier in class_like_constant.modifiers.iter() {
            walker.walk_modifier(modifier, context);
        }

        walker.walk_keyword(&class_like_constant.r#const, context);

        walker.walk_hint(&class_like_constant.hint, context);
        walker.walk_local_identifier(&class_like_constant.name, context);
        walker.walk_expression(&class_like_constant.value, context);

    }

    'arena Property as property => {
        for attribute_list in property.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        for modifier in property.modifiers.iter() {
            walker.walk_modifier(modifier, context);
        }

        walker.walk_hint(&property.hint, context);
        walker.walk_property_item(&property.item, context);
    }

    'arena PropertyItem as property_item => {
        match property_item {
            PropertyItem::Abstract(property_abstract_item) => {
                walker.walk_property_abstract_item(property_abstract_item, context);
            }
            PropertyItem::Concrete(property_concrete_item) => {
                walker.walk_property_concrete_item(property_concrete_item, context);
            }
        }
    }

    'arena PropertyAbstractItem as property_abstract_item => {
        walker.walk_variable(&property_abstract_item.variable, context);
    }

    'arena PropertyConcreteItem as property_concrete_item => {
        walker.walk_variable(&property_concrete_item.variable, context);
        walker.walk_expression(&property_concrete_item.value, context);
    }

    'arena FunctionLikeParameterList as function_like_parameter_list => {
        for parameter in function_like_parameter_list.parameters.iter() {
            walker.walk_function_like_parameter(parameter, context);
        }
    }

    'arena FunctionLikeParameter as function_like_parameter => {
        for attribute_list in function_like_parameter.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        for modifier in function_like_parameter.modifiers.iter() {
            walker.walk_modifier(modifier, context);
        }

        walker.walk_hint(&function_like_parameter.hint, context);
        walker.walk_variable(&function_like_parameter.variable, context);
        if let Some(default_value) = &function_like_parameter.default_value {
            walker.walk_function_like_parameter_default_value(default_value, context);
        }
    }

    'arena FunctionLikeParameterDefaultValue as function_like_parameter_default_value => {
        walker.walk_expression(&function_like_parameter_default_value.value, context);
    }

    'arena EnumCase as enum_case => {
        for attribute_list in enum_case.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        walker.walk_keyword(&enum_case.case, context);
        walker.walk_enum_case_item(&enum_case.item, context);
    }

    'arena EnumCaseItem as enum_case_item => {
        match enum_case_item {
            EnumCaseItem::Unit(enum_case_unit_item) => {
                walker.walk_enum_case_unit_item(enum_case_unit_item, context);
            }
            EnumCaseItem::Backed(enum_case_backed_item) => {
                walker.walk_enum_case_backed_item(enum_case_backed_item, context);
            }
        }
    }

    'arena EnumCaseUnitItem as enum_case_unit_item => {
        walker.walk_local_identifier(&enum_case_unit_item.name, context);
    }

    'arena EnumCaseBackedItem as enum_case_backed_item => {
        walker.walk_local_identifier(&enum_case_backed_item.name, context);
        walker.walk_expression(&enum_case_backed_item.value, context);
    }

    'arena Method as method => {
        for attribute_list in method.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        for modifier in method.modifiers.iter() {
            walker.walk_modifier(modifier, context);
        }

        walker.walk_keyword(&method.function, context);
        walker.walk_local_identifier(&method.name, context);
        walker.walk_function_like_parameter_list(&method.parameter_list, context);
        walker.walk_function_like_return_type_hint(&method.return_type_hint, context);

        walker.walk_method_body(&method.body, context);
    }

    'arena MethodBody as method_body => {
        match method_body {
            MethodBody::Abstract(method_abstract_body) => {
                walker.walk_method_abstract_body(method_abstract_body, context);
            }
            MethodBody::Concrete(method_concrete_body) => {
                walker.walk_block(method_concrete_body, context);
            }
        }
    }

    _ MethodAbstractBody as method_abstract_body => {
        // Do nothing by default
    }

    'arena FunctionLikeReturnTypeHint as function_like_return_type_hint => {
        walker.walk_hint(&function_like_return_type_hint.hint, context);
    }

    'arena Block as block => {
        for statement in block.statements.iter() {
            walker.walk_statement(statement, context);
        }
    }

    'arena Constant as constant => {
        for attribute_list in constant.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        walker.walk_keyword(&constant.r#const, context);
        walker.walk_local_identifier(&constant.name, context);
        walker.walk_expression(&constant.value, context);
    }

    'arena Function as function => {
        for attribute_list in function.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        walker.walk_keyword(&function.function, context);
        walker.walk_local_identifier(&function.name, context);
        walker.walk_function_like_parameter_list(&function.parameter_list, context);
        walker.walk_function_like_return_type_hint(&function.return_type_hint, context);

        walker.walk_block(&function.body, context);
    }


    'arena Try as r#try => {
        walker.walk_keyword(&r#try.r#try, context);
        walker.walk_block(&r#try.block, context);
        for catch in r#try.catch_clauses.iter() {
            walker.walk_try_catch_clause(catch, context);
        }

        if let Some(finally) = &r#try.finally_clause {
            walker.walk_try_finally_clause(finally, context);
        }
    }

    'arena TryCatchClause as try_catch_clause => {
        walker.walk_keyword(&try_catch_clause.catch, context);
        walker.walk_hint(&try_catch_clause.hint, context);
        if let Some(variable) = &try_catch_clause.variable {
            walker.walk_variable(variable, context);
        }

        walker.walk_block(&try_catch_clause.block, context);
    }

    'arena TryFinallyClause as try_finally_clause => {
        walker.walk_keyword(&try_finally_clause.finally, context);
        walker.walk_block(&try_finally_clause.block, context);
    }

    'arena Foreach as foreach => {
        walker.walk_keyword(&foreach.foreach, context);
        walker.walk_expression(foreach.expression, context);
        walker.walk_keyword(&foreach.r#as, context);
        walker.walk_foreach_target(&foreach.target, context);
        walker.walk_statement(foreach.body, context);
    }

    'arena ForeachTarget as foreach_target => {
        match foreach_target {
            ForeachTarget::Value(foreach_value_target) => {
                walker.walk_foreach_value_target(foreach_value_target, context);
            }
            ForeachTarget::KeyValue(foreach_key_value_target) => {
                walker.walk_foreach_key_value_target(foreach_key_value_target, context);
            }
        }
    }

    'arena ForeachValueTarget as foreach_value_target => {
        walker.walk_expression(foreach_value_target.value, context);
    }

    'arena ForeachKeyValueTarget as foreach_key_value_target => {
        walker.walk_expression(foreach_key_value_target.key, context);
        walker.walk_expression(foreach_key_value_target.value, context);
    }

    'arena For as r#for => {
        walker.walk_keyword(&r#for.r#for, context);

        for initialization in r#for.initializations.iter() {
            walker.walk_expression(initialization, context);
        }

        for condition in r#for.conditions.iter() {
            walker.walk_expression(condition, context);
        }

        for increment in r#for.increments.iter() {
            walker.walk_expression(increment, context);
        }

        walker.walk_statement(r#for.body, context);
    }

    'arena While as r#while => {
        walker.walk_keyword(&r#while.r#while, context);
        walker.walk_expression(r#while.condition, context);
        walker.walk_statement(r#while.body, context);
    }

    'arena DoWhile as do_while => {
        walker.walk_keyword(&do_while.r#do, context);
        walker.walk_statement(do_while.statement, context);
        walker.walk_keyword(&do_while.r#while, context);
        walker.walk_expression(do_while.condition, context);
    }

    'arena Continue as r#continue => {
        walker.walk_keyword(&r#continue.r#continue, context);
        if let Some(level) = &r#continue.level {
            walker.walk_expression(level, context);
        }
    }

    'arena Break as r#break => {
        walker.walk_keyword(&r#break.r#break, context);
        if let Some(level) = &r#break.level {
            walker.walk_expression(level, context);
        }
    }


    'arena If as r#if => {
        walker.walk_keyword(&r#if.r#if, context);
        walker.walk_expression(r#if.condition, context);
        walker.walk_if_body(&r#if.body, context);
    }

    'arena IfBody as if_body => {
        walker.walk_statement(if_body.statement, context);
        if let Some(else_clause) = &if_body.else_clause {
            walker.walk_if_else_clause(else_clause, context);
        }
    }

    'arena IfElseClause as if_else_clause => {
        walker.walk_keyword(&if_else_clause.r#else, context);
        walker.walk_statement(if_else_clause.statement, context);
    }

    'arena Return as r#return => {
        walker.walk_keyword(&r#return.r#return, context);
        if let Some(expression) = &r#return.value {
            walker.walk_expression(expression, context);
        }
    }

    'arena Defer as defer => {
        walker.walk_keyword(&defer.defer, context);
        walker.walk_expression(defer.expression, context);
    }

    'arena Spawn as spawn => {
        walker.walk_keyword(&spawn.spawn, context);
        walker.walk_block(&spawn.block, context);
    }

    'arena ExpressionStatement as statement_expression => {
        walker.walk_expression(statement_expression.expression, context);
    }


    'arena Expression as expression => {
        match expression {
            Expression::Parenthesized(parenthesized) => walker.walk_parenthesized(parenthesized, context),
            Expression::Tuple(tuple) => walker.walk_tuple(tuple, context),
            Expression::Binary(expr) => walker.walk_binary(expr, context),
            Expression::UnaryPrefix(operation) => walker.walk_unary_prefix(operation, context),
            Expression::UnaryPostfix(operation) => walker.walk_unary_postfix(operation, context),
            Expression::Literal(literal) => walker.walk_literal_expression(literal, context),
            Expression::Assignment(assignment) => {
                walker.walk_assignment(assignment, context)
            }
            Expression::Conditional(conditional) => {
                walker.walk_conditional(conditional, context)
            }
            Expression::Vec(vec) => walker.walk_vec(vec, context),
            Expression::Dict(dict) => walker.walk_dict(dict, context),
            Expression::ArrayAccess(array_access) => walker.walk_array_access(array_access, context),
            Expression::ArrayAppend(array_append) => walker.walk_array_append(array_append, context),
            Expression::Closure(closure) => walker.walk_closure(closure, context),
            Expression::ArrowFunction(arrow_function) => walker.walk_arrow_function(arrow_function, context),
            Expression::Async(r#async) => walker.walk_async(r#async, context),
            Expression::Await(r#await) => walker.walk_await(r#await, context),
            Expression::Concurrently(concurrently) => walker.walk_concurrently(concurrently, context),
            Expression::Variable(variable) => walker.walk_variable(variable, context),
            Expression::ConstantAccess(expr) => walker.walk_constant_access(expr, context),
            Expression::Identifier(identifier) => walker.walk_identifier(identifier, context),
            Expression::Match(r#match) => walker.walk_match(r#match, context),
            Expression::Yield(r#yield) => walker.walk_yield(r#yield, context),
            Expression::Throw(throw) => walker.walk_throw(throw, context),
            Expression::Call(call) => walker.walk_call(call, context),
            Expression::Access(access) => walker.walk_access(access, context),
            Expression::ClosureCreation(closure_creation) => {
                walker.walk_closure_creation(closure_creation, context)
            }
            Expression::Parent(keyword) => walker.walk_parent_keyword(keyword, context),
            Expression::Static(keyword) => walker.walk_static_keyword(keyword, context),
            Expression::Self_(keyword) => walker.walk_self_keyword(keyword, context),
            Expression::Instantiation(instantiation) => walker.walk_instantiation(instantiation, context),
            Expression::Pipe(pipe) => walker.walk_pipe(pipe, context),
        }
    }

    'arena Binary as binary => {
        walker.walk_expression(binary.lhs, context);
        walker.walk_binary_operator(&binary.operator, context);
        walker.walk_expression(binary.rhs, context);
    }

    'arena BinaryOperator as binary_operator => {
        match binary_operator {
            BinaryOperator::Instanceof(keyword)
            | BinaryOperator::LowAnd(keyword)
            | BinaryOperator::LowOr(keyword)
            | BinaryOperator::LowXor(keyword) => {
                walker.walk_keyword(keyword, context);
            }
            _ => {}
        }
    }

    'arena UnaryPrefix as unary_prefix => {
        walker.walk_unary_prefix_operator(&unary_prefix.operator, context);
        walker.walk_expression(unary_prefix.operand, context);
    }

    _ UnaryPrefixOperator as unary_prefix_operator => {
        // Do nothing
    }

    'arena UnaryPostfix as unary_postfix => {
        walker.walk_expression(unary_postfix.operand, context);
        walker.walk_unary_postfix_operator(&unary_postfix.operator, context);
    }

    _ UnaryPostfixOperator as unary_postfix_operator => {
        // Do nothing
    }

    'arena Parenthesized as parenthesized => {
        walker.walk_expression(parenthesized.expression, context)
    }

    'arena Tuple as tuple => {
        for element in tuple.elements.iter() {
            walker.walk_expression(element, context);
        }
    }

    'arena Literal as literal_expression => {
        match literal_expression {
            Literal::String(string) => walker.walk_literal_string(string, context),
            Literal::Integer(integer) => walker.walk_literal_integer(integer, context),
            Literal::Float(float) => walker.walk_literal_float(float, context),
            Literal::True(keyword) => walker.walk_true_keyword(keyword, context),
            Literal::False(keyword) => walker.walk_false_keyword(keyword, context),
            Literal::Null(keyword) => walker.walk_null_keyword(keyword, context),
        }
    }

    'arena LiteralString as literal_string => {
        // Do nothing by default
    }

    'arena LiteralInteger as literal_integer => {
        // Do nothing by default
    }

    'arena LiteralFloat as literal_float => {
        // Do nothing by default
    }

    'arena Keyword as true_keyword => {
        // Do nothing by default
    }

    'arena Keyword as false_keyword => {
        // Do nothing by default
    }

    'arena Keyword as null_keyword => {
        // Do nothing by default
    }

    'arena Assignment as assignment => {
        walker.walk_expression(assignment.lhs, context);
        walker.walk_assignment_operator(&assignment.operator, context);
        walker.walk_expression(assignment.rhs, context);
    }

    _ AssignmentOperator as assignment_operator => {
        // Do nothing
    }

    'arena Conditional as conditional => {
        walker.walk_expression(conditional.condition, context);
        if let Some(then) = &conditional.then {
            walker.walk_expression(then, context);
        }

        walker.walk_expression(conditional.r#else, context);
    }

    'arena VecArray as vec => {
        walker.walk_keyword(&vec.vec, context);
        for element in vec.elements.iter() {
            walker.walk_vec_element(element, context);
        }
    }

    'arena VecElement as vec_element => {
        match vec_element {
            VecElement::Value(value_array_element) => {
                walker.walk_value_array_element(value_array_element, context);
            }
            VecElement::Variadic(variadic_array_element) => {
                walker.walk_variadic_array_element(variadic_array_element, context);
            }
        }
    }

    'arena DictArray as dict => {
        walker.walk_keyword(&dict.dict, context);
        for element in dict.elements.iter() {
            walker.walk_dict_element(element, context);
        }
    }

    'arena DictElement as dict_element => {
        match dict_element {
            DictElement::KeyValue(key_value_array_element) => {
                walker.walk_key_value_array_element(key_value_array_element, context);
            }
            DictElement::Variadic(variadic_array_element) => {
                walker.walk_variadic_array_element(variadic_array_element, context);
            }
        }
    }

    'arena KeyValueArrayElement as key_value_array_element => {
        walker.walk_expression(key_value_array_element.key, context);
        walker.walk_expression(key_value_array_element.value, context);
    }

    'arena ValueArrayElement as value_array_element => {
        walker.walk_expression(value_array_element.value, context);
    }

    'arena VariadicArrayElement as variadic_array_element => {
        walker.walk_expression(variadic_array_element.value, context);
    }

    'arena ArrayAccess as array_access => {
        walker.walk_expression(array_access.array, context);
        walker.walk_expression(array_access.index, context);
    }

    'arena ArrayAppend as array_append => {
        walker.walk_expression(array_append.array, context);
    }

    'arena Closure as closure => {
        for attribute_list in closure.attribute_lists.iter() {
                walker.walk_attribute_list(attribute_list, context);
            }

        if let Some(keyword) = &closure.r#static {
            walker.walk_keyword(keyword, context);
        }

        walker.walk_keyword(&closure.function, context);
        walker.walk_function_like_parameter_list(&closure.parameter_list, context);
        if let Some(use_clause) = &closure.use_clause {
            walker.walk_closure_use_clause(use_clause, context);
        }

        walker.walk_function_like_return_type_hint(&closure.return_type_hint, context);

        walker.walk_block(&closure.body, context);
    }

    'arena ClosureUseClause as closure_use_clause => {
        for variable in closure_use_clause.variables.iter() {
            walker.walk_closure_use_clause_variable(variable, context);
        }
    }

    'arena ClosureUseClauseVariable as closure_use_clause_variable => {
        walker.walk_variable(&closure_use_clause_variable.variable, context);
    }

    'arena ArrowFunction as arrow_function => {
        for attribute_list in arrow_function.attribute_lists.iter() {
            walker.walk_attribute_list(attribute_list, context);
        }

        if let Some(keyword) = &arrow_function.r#static {
            walker.walk_keyword(keyword, context);
        }

        walker.walk_keyword(&arrow_function.r#fn, context);
        walker.walk_function_like_parameter_list(&arrow_function.parameter_list, context);

        walker.walk_function_like_return_type_hint(&arrow_function.return_type_hint, context);

        walker.walk_expression(arrow_function.expression, context);
    }

    'arena Async as r#async => {
        walker.walk_keyword(&r#async.r#async, context);
        walker.walk_expression(r#async.expression, context);
    }

    'arena Await as r#await => {
        walker.walk_keyword(&r#await.r#await, context);
        walker.walk_expression(r#await.expression, context);
    }

    'arena Concurrently as concurrently => {
        walker.walk_keyword(&concurrently.concurrently, context);
        for expression in concurrently.expressions.iter() {
            walker.walk_expression(expression, context);
        }
    }

    'arena Variable as variable => {
        // Do nothing by default
    }

    'arena Identifier as identifier => {
        match identifier {
            Identifier::Local(local_identifier) => walker.walk_local_identifier(local_identifier, context),
            Identifier::Qualified(qualified_identifier) => walker.walk_qualified_identifier(qualified_identifier, context),
            Identifier::FullyQualified(fully_qualified_identifier) => walker.walk_fully_qualified_identifier(fully_qualified_identifier, context),
        };
    }

    'arena LocalIdentifier as local_identifier => {
        // Do nothing by default
    }

    'arena QualifiedIdentifier as qualified_identifier => {
        // Do nothing by default
    }

    'arena FullyQualifiedIdentifier as fully_qualified_identifier => {
        // Do nothing by default
    }

    'arena Match as r#match => {
        walker.walk_keyword(&r#match.r#match, context);
        walker.walk_expression(r#match.expression, context);
        for arm in r#match.arms.iter() {
            walker.walk_match_arm(arm, context);
        }
    }

    'arena MatchArm as match_arm => {
        match match_arm {
            MatchArm::Expression(expression_match_arm) => {
                walker.walk_match_expression_arm(expression_match_arm, context);
            }
            MatchArm::Default(default_match_arm) => {
                walker.walk_match_default_arm(default_match_arm, context);
            }
        }
    }

    'arena MatchExpressionArm as match_expression_arm => {
        for condition in match_expression_arm.conditions.iter() {
            walker.walk_expression(condition, context);
        }

        walker.walk_expression(match_expression_arm.expression, context);
    }

    'arena MatchDefaultArm as match_default_arm => {
        walker.walk_keyword(&match_default_arm.r#default, context);
        walker.walk_expression(match_default_arm.expression, context);
    }

    'arena Yield as r#yield => {
        match r#yield {
            Yield::Value(yield_value) => {
                walker.walk_yield_value(yield_value, context);
            }
            Yield::Pair(yield_pair) => {
                walker.walk_yield_pair(yield_pair, context);
            }
            Yield::From(yield_from) => {
                walker.walk_yield_from(yield_from, context);
            }
        }
    }

    'arena YieldValue as yield_value => {
        walker.walk_keyword(&yield_value.r#yield, context);

        if let Some(value) = &yield_value.value {
            walker.walk_expression(value, context);
        }
    }

    'arena YieldPair as yield_pair => {
        walker.walk_keyword(&yield_pair.r#yield, context);
        walker.walk_expression(yield_pair.key, context);
        walker.walk_expression(yield_pair.value, context);
    }

    'arena YieldFrom as yield_from => {
        walker.walk_keyword(&yield_from.r#yield, context);
        walker.walk_keyword(&yield_from.from, context);
        walker.walk_expression(yield_from.iterator, context);
    }

    'arena Throw as r#throw => {
        walker.walk_keyword(&r#throw.r#throw, context);
        walker.walk_expression(r#throw.exception, context);
    }

    'arena Call as call => {
        match call {
            Call::Function(function_call) => {
                walker.walk_function_call(function_call, context);
            }
            Call::Method(method_call) => {
                walker.walk_method_call(method_call, context);
            }
            Call::NullSafeMethod(null_safe_method_call) => {
                walker.walk_null_safe_method_call(null_safe_method_call, context);
            }
            Call::StaticMethod(static_method_call) => {
                walker.walk_static_method_call(static_method_call, context);
            }
        }
    }

    'arena FunctionCall as function_call => {
        walker.walk_expression(function_call.function, context);
        walker.walk_argument_list(&function_call.argument_list, context);
    }

    'arena MethodCall as method_call => {
        walker.walk_expression(method_call.object, context);
        walker.walk_local_identifier(&method_call.method, context);
        walker.walk_argument_list(&method_call.argument_list, context);
    }

    'arena NullSafeMethodCall as null_safe_method_call => {
        walker.walk_expression(null_safe_method_call.object, context);
        walker.walk_local_identifier(&null_safe_method_call.method, context);
        walker.walk_argument_list(&null_safe_method_call.argument_list, context);
    }

    'arena StaticMethodCall as static_method_call => {
        walker.walk_expression(static_method_call.class, context);
        walker.walk_local_identifier(&static_method_call.method, context);
        walker.walk_argument_list(&static_method_call.argument_list, context);
    }

    'arena ConstantAccess as constant_access => {
        walker.walk_identifier(&constant_access.name, context);
    }

    'arena Access as access => {
        match access {
            Access::Property(property_access) => {
                walker.walk_property_access(property_access, context);
            }
            Access::NullSafeProperty(null_safe_property_access) => {
                walker.walk_null_safe_property_access(null_safe_property_access, context);
            }
            Access::StaticProperty(static_property_access) => {
                walker.walk_static_property_access(static_property_access, context);
            }
            Access::ClassConstant(class_constant_access) => {
                walker.walk_class_constant_access(class_constant_access, context);
            }
        }
    }

    'arena PropertyAccess as property_access => {
        walker.walk_expression(property_access.object, context);
        walker.walk_local_identifier(&property_access.property, context);
    }

    'arena NullSafePropertyAccess as null_safe_property_access => {
        walker.walk_expression(null_safe_property_access.object, context);
        walker.walk_local_identifier(&null_safe_property_access.property, context);
    }

    'arena StaticPropertyAccess as static_property_access => {
        walker.walk_expression(static_property_access.class, context);
        walker.walk_variable(&static_property_access.property, context);
    }

    'arena ClassConstantAccess as class_constant_access => {
        walker.walk_expression(class_constant_access.class, context);
        walker.walk_local_identifier(&class_constant_access.constant, context);
    }

    'arena ClosureCreation as closure_creation => {
        match closure_creation {
            ClosureCreation::Function(function_closure_creation) => {
                walker.walk_function_closure_creation(function_closure_creation, context);
            }
            ClosureCreation::Method(method_closure_creation) => {
                walker.walk_method_closure_creation(method_closure_creation, context);
            }
            ClosureCreation::StaticMethod(static_method_closure_creation) => {
                walker.walk_static_method_closure_creation(static_method_closure_creation, context);
            }
        }
    }

    'arena FunctionClosureCreation as function_closure_creation => {
        walker.walk_expression(function_closure_creation.function, context);
    }

    'arena MethodClosureCreation as method_closure_creation => {
        walker.walk_expression(method_closure_creation.object, context);
        walker.walk_local_identifier(&method_closure_creation.method, context);
    }

    'arena StaticMethodClosureCreation as static_method_closure_creation => {
        walker.walk_expression(static_method_closure_creation.class, context);
        walker.walk_local_identifier(&static_method_closure_creation.method, context);
    }

    'arena Keyword as parent_keyword => {
        // Do nothing by default
    }

    'arena Keyword as static_keyword => {
        // Do nothing by default
    }

    'arena Keyword as self_keyword => {
        // Do nothing by default
    }

    'arena Instantiation as instantiation => {
        walker.walk_keyword(&instantiation.new, context);
        walker.walk_expression(instantiation.class, context);
        if let Some(argument_list) = &instantiation.argument_list {
            walker.walk_argument_list(argument_list, context);
        }
    }

    'arena Pipe as pipe => {
        walker.walk_expression(pipe.input, context);
        walker.walk_expression(pipe.callable, context);
    }

    'arena TypeHint as hint => {
        match hint {
            TypeHint::Identifier(generic_id) => {
                walker.walk_identifier(&generic_id.identifier, context);
                if let Some(type_arguments) = &generic_id.type_arguments {
                    for hint in type_arguments.hints.iter() { walker.walk_hint(hint, context); }
                }
            }
            TypeHint::Parenthesized { hint: inner, .. } => {
                walker.walk_hint(inner, context);
            }
            TypeHint::Union(hints) | TypeHint::Intersection(hints) => {
                for h in hints.iter() {
                    walker.walk_hint(h, context);
                }
            }
            TypeHint::Tuple { hints, .. } => {
                for hint in hints.iter() { walker.walk_hint(hint, context); }
            }
            TypeHint::Function { parameters, return_type, r#fn, .. } => {
                walker.walk_keyword(r#fn, context);
                for param in parameters.iter() {
                    walker.walk_hint(&param.hint, context);
                }
                walker.walk_hint(return_type, context);
            }
            TypeHint::Null(keyword) |
            TypeHint::Bool(keyword) |
            TypeHint::Int(keyword) |
            TypeHint::Uint(keyword) |
            TypeHint::Float(keyword) |
            TypeHint::String(keyword) |
            TypeHint::Char(keyword) |
            TypeHint::Void(keyword) |
            TypeHint::Never(keyword) |
            TypeHint::Mixed(keyword) |
            TypeHint::Static(keyword) |
            TypeHint::Self_(keyword) => {
                walker.walk_keyword(keyword, context);
            }
            TypeHint::Vec(keyword, type_arguments) | TypeHint::Dict(keyword, type_arguments) => {
                walker.walk_keyword(keyword, context);
                for hint in type_arguments.hints.iter() { walker.walk_hint(hint, context); }
            }
        }
    }

    'arena Keyword as keyword => {
        // Do nothing by default
    }
}
