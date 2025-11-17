use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_property_with_attributes_and_modifiers(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
        modifiers: Sequence<'arena, Modifier<'arena>>,
    ) -> Result<Property<'arena>, ParseError> {
        Ok(Property {
            attribute_lists: attributes,
            modifiers,
            hint: self.parse_type_hint(state)?,
            item: self.parse_property_item(state)?,
            semicolon: self.expect_span(state, T![";"])?,
        })
    }

    pub(crate) fn parse_property_item(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<PropertyItem<'arena>, ParseError> {
        let next = state.cursor.lookahead(1)?;

        Ok(match next.map(|t| t.kind) {
            Some(T!["="]) => PropertyItem::Concrete(self.parse_property_concrete_item(state)?),
            _ => PropertyItem::Abstract(self.parse_property_abstract_item(state)?),
        })
    }

    pub(crate) fn parse_property_abstract_item(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<PropertyAbstractItem<'arena>, ParseError> {
        Ok(PropertyAbstractItem {
            variable: self.parse_variable(state)?,
        })
    }

    pub(crate) fn parse_property_concrete_item(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<PropertyConcreteItem<'arena>, ParseError> {
        Ok(PropertyConcreteItem {
            variable: self.parse_variable(state)?,
            equals: self.expect_span(state, T!["="])?,
            value: self.parse_expression(state)?,
        })
    }
}
