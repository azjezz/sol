use bumpalo::Bump;
use bumpalo::collections::Vec;

use sol_source::HasSourceId;
use sol_source::Source;
use sol_span::Span;

use crate::T;
use crate::ast::Program;
use crate::ast::ast::Keyword;
use crate::ast::sequence::Sequence;
use crate::lexer::Lexer;
use crate::lexer::TokenCursor;

use crate::error::ParseError;
use crate::lexer::input::Input;
use crate::token::Token;
use crate::token::TokenKind;

mod internal;

pub struct ParserState<'input, 'arena> {
    pub(crate) cursor: TokenCursor<'input, 'arena>,
    /// Tracks when we've split a `>>` token into two `>` for nested generics.
    /// When we encounter `>>` while closing a generic, we save it here and use
    /// the first `>`. On the next generic close, we consume the saved `>>` token
    /// to use its second `>`.
    pub(crate) ignored_shift_at: Option<Token<'arena>>,
}

/// Stateless parser that holds only a reference to the arena
pub struct Parser<'arena> {
    pub(crate) arena: &'arena Bump,
}

impl<'arena> Parser<'arena> {
    /// Create a new parser with the given arena
    pub fn new(arena: &'arena Bump) -> Self {
        Self { arena }
    }

    /// Parse a source file into a program
    pub fn parse(&self, source: &Source) -> (&'arena Program<'arena>, Option<ParseError>) {
        let source_text = self.arena.alloc_str(source.contents.as_ref());
        let input = Input::new(source.id, source_text.as_bytes());
        let lexer = Lexer::new(self.arena, input);

        let cursor = TokenCursor::new(self.arena, lexer);
        let mut state = ParserState {
            cursor,
            ignored_shift_at: None,
        };

        let mut error = None;
        let statements = {
            let mut statements = Vec::new_in(self.arena);

            loop {
                match state.cursor.lookahead(0) {
                    Ok(Some(_)) => match self.parse_statement(&mut state) {
                        Ok(statement) => {
                            statements.push(statement);
                        }
                        Err(parse_error) => {
                            error = Some(parse_error);

                            break;
                        }
                    },
                    Ok(None) => {
                        break;
                    }
                    Err(parse_error) => {
                        error = Some(parse_error);

                        break;
                    }
                }
            }

            statements
        };

        // Check for leftover shift token (indicates mismatched generics)
        if error.is_none()
            && let Some(token) = state.ignored_shift_at
        {
            const EXPECTED: &[TokenKind] = &[T![">"]];
            error = Some(self.unexpected(&mut state, Some(token), EXPECTED));
        }

        let program = self.arena.alloc(Program {
            source_id: state.cursor.source_id(),
            source_text,
            statements: Sequence::new(statements),
            trivia: state.cursor.get_trivia(self.arena),
        });

        (program, error)
    }

    /// Helper to consume a token and extract its span.
    /// Equivalent to `state.cursor.eat(kind)?.span`
    #[inline]
    pub(crate) fn expect_span(
        &self,
        state: &mut ParserState<'_, 'arena>,
        kind: TokenKind,
    ) -> Result<Span, ParseError> {
        state.cursor.eat(kind).map(|token| token.span)
    }

    /// Helper to consume a token and convert it to a Keyword.
    #[inline]
    pub(crate) fn expect_keyword(
        &self,
        state: &mut ParserState<'_, 'arena>,
        kind: TokenKind,
    ) -> Result<Keyword<'arena>, ParseError> {
        state.cursor.eat(kind).map(to_keyword)
    }

    /// Helper to maybe consume a token and convert it to a Keyword if present.
    #[inline]
    pub(crate) fn maybe_expect_keyword(
        &self,
        state: &mut ParserState<'_, 'arena>,
        kind: TokenKind,
    ) -> Result<Option<Keyword<'arena>>, ParseError> {
        if state.cursor.is_at(kind)? {
            Ok(Some(state.cursor.eat(kind).map(to_keyword)?))
        } else {
            Ok(None)
        }
    }

    /// Helper to consume any token and convert it to a Keyword.
    #[inline]
    pub(crate) fn expect_any_keyword(
        &self,
        state: &mut ParserState<'_, 'arena>,
    ) -> Result<Keyword<'arena>, ParseError> {
        state.cursor.consume().map(to_keyword)
    }

    /// Helper to maybe consume a token if it matches the expected kind.
    /// Returns Some(Token) if the token matches and was consumed, None otherwise.
    #[inline]
    pub(crate) fn maybe_expect(
        &self,
        state: &mut ParserState<'_, 'arena>,
        kind: TokenKind,
    ) -> Result<Option<Token<'arena>>, ParseError> {
        if state.cursor.is_at(kind)? {
            Ok(Some(state.cursor.eat(kind)?))
        } else {
            Ok(None)
        }
    }

    /// Creates an unexpected token/EOF error.
    #[inline]
    pub(crate) fn unexpected(
        &self,
        state: &mut ParserState<'_, 'arena>,
        found: Option<Token<'arena>>,
        expected_one_of: &[TokenKind],
    ) -> ParseError {
        if let Some(token) = found {
            ParseError::UnexpectedToken(expected_one_of.to_vec(), token.kind, token.span)
        } else {
            ParseError::UnexpectedEndOfFile(
                expected_one_of.to_vec(),
                state.cursor.source_id(),
                state.cursor.current_position(),
            )
        }
    }
}

/// Converts a Token to a Keyword.
#[inline]
pub(crate) fn to_keyword(token: Token) -> Keyword {
    Keyword {
        span: token.span,
        value: token.value,
    }
}

/// Legacy entry point for backwards compatibility
pub fn parse_source<'arena>(
    arena: &'arena Bump,
    source: &Source,
) -> (&'arena Program<'arena>, Option<ParseError>) {
    Parser::new(arena).parse(source)
}
