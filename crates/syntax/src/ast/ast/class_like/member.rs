use serde::Serialize;
use strum::Display;

use sol_span::HasSpan;
use sol_span::Span;

use crate::ast::Sequence;
use crate::ast::ast::class_like::constant::ClassLikeConstant;
use crate::ast::ast::class_like::enum_case::EnumCase;
use crate::ast::ast::class_like::method::Method;
use crate::ast::ast::class_like::property::Property;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
#[repr(u8)]
pub enum ClassLikeMember<'arena> {
    Constant(ClassLikeConstant<'arena>),
    Property(Property<'arena>),
    EnumCase(EnumCase<'arena>),
    Method(Method<'arena>),
}

impl ClassLikeMember<'_> {
    #[inline]
    pub const fn is_constant(&self) -> bool {
        matches!(self, ClassLikeMember::Constant(_))
    }

    #[inline]
    pub const fn is_property(&self) -> bool {
        matches!(self, ClassLikeMember::Property(_))
    }

    #[inline]
    pub const fn is_enum_case(&self) -> bool {
        matches!(self, ClassLikeMember::EnumCase(_))
    }

    #[inline]
    pub const fn is_method(&self) -> bool {
        matches!(self, ClassLikeMember::Method(_))
    }
}

impl<'arena> Sequence<'arena, ClassLikeMember<'arena>> {
    pub fn contains_constants(&self) -> bool {
        self.iter()
            .any(|member| matches!(member, ClassLikeMember::Constant(_)))
    }

    pub fn contains_properties(&self) -> bool {
        self.iter()
            .any(|member| matches!(member, ClassLikeMember::Property(_)))
    }

    pub fn contains_enum_cases(&self) -> bool {
        self.iter()
            .any(|member| matches!(member, ClassLikeMember::EnumCase(_)))
    }

    pub fn contains_methods(&self) -> bool {
        self.iter()
            .any(|member| matches!(member, ClassLikeMember::Method(_)))
    }
}

impl HasSpan for ClassLikeMember<'_> {
    fn span(&self) -> Span {
        match self {
            ClassLikeMember::Constant(constant) => constant.span(),
            ClassLikeMember::Property(property) => property.span(),
            ClassLikeMember::EnumCase(enum_case) => enum_case.span(),
            ClassLikeMember::Method(method) => method.span(),
        }
    }
}
