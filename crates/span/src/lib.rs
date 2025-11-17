//! Provides fundamental types for source code location tracking.
//!
//! This crate defines the core primitive [`Span`] used throughout
//! sol to identify specific locations in sources. It also provides
//! the generic trait [`HasSpan`] to abstract over any syntax
//! tree node or token that has a location.

use std::ops::Range;

use serde::Deserialize;
use serde::Serialize;

use sol_source::HasSourceId;
use sol_source::SourceId;

/// Represents a contiguous range of source code within a single source.
///
/// A `Span` is defined by a `start` and `end` [`u32`], marking the beginning
/// (inclusive) and end (exclusive) of a source code segment, along with the
/// `SourceId` of the source file it belongs to.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub struct Span(
    /// The unique identifier of the source this span belongs to.
    pub SourceId,
    /// The start position is inclusive, meaning it includes the byte at this position.
    pub u32,
    /// The end position is exclusive, meaning it does not include the byte at this position.
    pub u32,
);

/// A trait for types that cover a span of source code.
pub trait HasSpan {
    /// Returns the source span.
    fn span(&self) -> Span;

    /// A convenience method to get the starting position of the span.
    fn start_position(&self) -> u32 {
        self.span().1
    }

    /// A convenience method to get the ending position of the span.
    fn end_position(&self) -> u32 {
        self.span().2
    }
}

impl Span {
    /// Creates a new `Span` from a start and end position.
    ///
    /// # Panics
    ///
    /// In debug builds, this will panic if the start and end positions are not
    /// from the same file (unless one is a dummy position).
    pub const fn new(source_id: SourceId, start: u32, end: u32) -> Self {
        debug_assert!(
            source_id.is_zero() || start <= end,
            "Span start must be less than or equal to end"
        );

        Self(source_id, start, end)
    }

    /// Creates a new `Span` with a zero-length, starting and ending at the same position.
    pub const fn zero() -> Self {
        Self::new(SourceId::zero(), 0, 0)
    }

    /// Checks if this span is a zero-length span, meaning it starts and ends at the same position.
    pub const fn is_zero(&self) -> bool {
        self.1 == self.2
    }

    /// Returns the start position of this span.
    pub const fn start(&self) -> u32 {
        self.1
    }

    /// Returns the end position of this span.
    pub const fn end(&self) -> u32 {
        self.2
    }

    /// Creates a new span that encompasses both `self` and `other`.
    /// The new span starts at `self.1` and ends at `other.2`.
    pub const fn encompass(&self, other: &Span) -> Span {
        Span::new(self.0, self.1, other.2)
    }

    /// Creates a new span that starts at the beginning of this span
    /// and ends at the specified position.
    pub fn until(&self, position: u32) -> Span {
        Span::new(self.0, self.1, position)
    }

    /// Creates a new span that starts at the specified position
    /// and ends at the end of this span.
    pub fn from(&self, position: u32) -> Span {
        Span::new(self.0, position, self.2)
    }

    /// Checks if a position is contained within this span's byte offsets.
    pub fn contains(&self, position: u32) -> bool {
        self.1 <= position && position < self.2
    }

    /// Converts the span to a `Range<u32>` of its byte offsets.
    pub fn to_range(&self) -> Range<u32> {
        self.1..self.2
    }

    /// Converts the span to a tuple of byte offsets.
    pub fn to_tuple(&self) -> (u32, u32) {
        (self.1, self.2)
    }

    /// Returns the length of the span in bytes.
    pub fn length(&self) -> u32 {
        self.2.saturating_sub(self.1)
    }

    /// Checks if this span is completely before the specified position.
    pub fn is_before(&self, other: u32) -> bool {
        self.2 <= other
    }

    /// Checks if this span is completely after the specified position.
    pub fn is_after(&self, other: u32) -> bool {
        self.1 >= other
    }
}

impl HasSourceId for Span {
    fn source_id(&self) -> SourceId {
        self.0
    }
}

/// Ergonomic blanket impl for references.
impl<T: HasSpan> HasSpan for &T {
    fn span(&self) -> Span {
        (*self).span()
    }
}

impl<T: HasSpan> HasSpan for Box<T> {
    fn span(&self) -> Span {
        self.as_ref().span()
    }
}

impl From<Span> for Range<u32> {
    fn from(span: Span) -> Range<u32> {
        span.to_range()
    }
}

impl From<&Span> for Range<u32> {
    fn from(span: &Span) -> Range<u32> {
        span.to_range()
    }
}

impl From<Span> for Range<usize> {
    fn from(span: Span) -> Range<usize> {
        let start = span.1 as usize;
        let end = span.2 as usize;

        start..end
    }
}

impl From<&Span> for Range<usize> {
    fn from(span: &Span) -> Range<usize> {
        let start = span.1 as usize;
        let end = span.2 as usize;

        start..end
    }
}

impl std::fmt::Display for Span {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..{}", self.1, self.2)
    }
}
