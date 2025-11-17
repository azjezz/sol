use crate::T;
use crate::ast::ast::*;
use crate::ast::sequence::Sequence;
use crate::error::ParseError;
use crate::parser::Parser;
use crate::parser::ParserState;

impl<'arena> Parser<'arena> {
    pub(crate) fn parse_enum_case_with_attributes(
        &self,
        state: &mut ParserState<'_, 'arena>,
        attributes: Sequence<'arena, AttributeList<'arena>>,
    ) -> Result<EnumCase<'arena>, ParseError> {
        Ok(EnumCase {
            attribute_lists: attributes,
            case: self.expect_keyword(state, T!["case"])?,
            item: self.parse_enum_case_item(state)?,
            semicolon: self.expect_span(state, T![";"])?,
        })
    }

    pub(crate) fn parse_enum_case_item(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<EnumCaseItem<'arena>, ParseError> {
        let name = self.parse_local_identifier(state)?;

        Ok(match state.cursor.lookahead(0)?.map(|t| t.kind) {
            Some(T!["="]) => {
                let equals = self.expect_span(state, T!["="])?;
                let value = self.parse_expression(state)?;

                EnumCaseItem::Backed(EnumCaseBackedItem {
                    name,
                    equals,
                    value,
                })
            }
            _ => EnumCaseItem::Unit(EnumCaseUnitItem { name }),
        })
    }
}
