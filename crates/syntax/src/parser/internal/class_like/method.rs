use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_method_with_attributes_and_modifiers(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
        modifiers: Sequence<'arena, Modifier<'arena>>,
    ) -> Result<Method<'arena>, ParseError> {
        Ok(Method {
            attribute_lists: attributes,
            modifiers,
            function: self.expect_keyword(state, T!["function"])?,
            name: self.parse_local_identifier(state)?,
            type_parameters: self.parse_optional_type_parameter_list(state)?,
            parameter_list: self.parse_function_like_parameter_list(state)?,
            return_type_hint: self.parse_function_like_return_type_hint(state)?,
            where_clause: self.parse_optional_where_clause(state)?,
            body: self.parse_method_body(state)?,
        })
    }

    pub(crate) fn parse_method_body(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<MethodBody<'arena>, ParseError> {
        let next = state.cursor.lookahead(0)?;
        Ok(match next.map(|t| t.kind) {
            Some(T![";"]) => MethodBody::Abstract(MethodAbstractBody {
                semicolon: state.cursor.consume()?.span,
            }),
            _ => MethodBody::Concrete(self.parse_block(state)?),
        })
    }
}
