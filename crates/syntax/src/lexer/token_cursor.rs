use std::collections::VecDeque;
use std::fmt::Debug;

use bumpalo::Bump;
use bumpalo::collections::CollectIn;
use bumpalo::collections::Vec;

use sol_source::HasSourceId;

use crate::ast::sequence::Sequence;
use crate::ast::trivia::Trivia;
use crate::ast::trivia::TriviaKind;
use crate::error::ParseError;
use crate::error::SyntaxError;
use crate::lexer::Lexer;
use crate::token::Token;
use crate::token::TokenKind;

#[derive(Debug)]
pub struct TokenCursor<'input, 'arena> {
    lexer: Lexer<'input, 'arena>,
    buffer: VecDeque<Token<'arena>>,
    trivia: Vec<'arena, Token<'arena>>,
    position: u32,
}

impl<'input, 'arena> TokenCursor<'input, 'arena> {
    pub fn new(arena: &'arena Bump, lexer: Lexer<'input, 'arena>) -> TokenCursor<'input, 'arena> {
        let position = lexer.get_position();

        TokenCursor {
            lexer,
            buffer: VecDeque::new(),
            trivia: Vec::new_in(arena),
            position,
        }
    }

    #[inline]
    pub const fn current_position(&self) -> u32 {
        self.position
    }

    /// Consumes and returns the next significant token.
    ///
    /// Advances the cursor's position.
    ///
    /// # Returns
    ///
    /// - `Ok(Token)`: The next significant token.
    /// - `Err(ParseError::UnexpectedEndOfFile)`: If EOF is reached.
    /// - `Err(ParseError::SyntaxError)`: If the underlying lexer returned an error.
    #[inline]
    pub fn consume(&mut self) -> Result<Token<'arena>, ParseError> {
        match self.advance() {
            Some(Ok(token)) => Ok(token),
            Some(Err(error)) => Err(error.into()),
            None => Err(self.unexpected(None, &[])),
        }
    }

    /// Consumes the next token *only if* it matches the expected `kind`.
    ///
    /// Advances the cursor's position if the token matches.
    ///
    /// # Returns
    ///
    /// - `Ok(Token)`: If the next token matches `kind`.
    /// - `Err(ParseError::UnexpectedToken)`: If the next token does *not* match `kind`.
    /// - `Err(ParseError::UnexpectedEndOfFile)`: If EOF is reached.
    /// - `Err(ParseError::SyntaxError)`: If the underlying lexer returned an error.
    #[inline]
    pub fn eat(&mut self, kind: TokenKind) -> Result<Token<'arena>, ParseError> {
        let token = self.consume()?;

        if kind == token.kind {
            Ok(token)
        } else {
            Err(self.unexpected(Some(token), &[kind]))
        }
    }

    /// Checks if the next token matches the expected `kind` without consuming it.
    ///
    /// # Returns
    ///
    /// - `Ok(bool)`: `true` if the next token matches `kind`, `false` otherwise or on EOF.
    /// - `Err(ParseError)`: If the underlying lexer produced an error.
    #[inline]
    pub fn is_at(&mut self, kind: TokenKind) -> Result<bool, ParseError> {
        Ok(match self.lookahead(0)? {
            Some(token) => token.kind == kind,
            None => false,
        })
    }

    /// Peeks at the next significant token without consuming it.
    ///
    /// Requires `&mut self` as it might need to fill the buffer.
    ///
    /// # Returns
    ///
    /// - `Ok(Token)`: A copy of the next significant token.
    /// - `Err(ParseError::UnexpectedEndOfFile)`: If EOF is reached.
    /// - `Err(ParseError)`: If the underlying lexer produced an error while peeking.
    #[inline]
    pub fn peek(&mut self) -> Result<Token<'arena>, ParseError> {
        match self.lookahead(0)? {
            Some(token) => Ok(token),
            None => Err(self.unexpected(None, &[])),
        }
    }

    /// Peeks at the nth (0-indexed) significant token ahead without consuming it.
    ///
    /// `lookahead(0)` is equivalent to `peek()`, but returns `Ok(None)` on EOF
    /// instead of an error. Requires `&mut self` as it might need to fill the buffer.
    ///
    /// # Returns
    ///
    /// - `Ok(Some(Token))`: If the nth token exists.
    /// - `Ok(None)`: If EOF is reached before the nth token.
    /// - `Err(ParseError)`: If the underlying lexer produced an error.
    #[inline]
    pub fn lookahead(&mut self, n: usize) -> Result<Option<Token<'arena>>, ParseError> {
        // Ensure the buffer has at least n+1 tokens (or propagate EOF/error).
        match self.fill_buffer(n + 1) {
            Ok(true) => Ok(self.buffer.get(n).copied()),
            Ok(false) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Consumes the trivia tokens collected by the lexer and returns them.
    ///
    /// This is typically called once at the end of the parsing process.
    #[inline]
    pub fn get_trivia(&mut self, arena: &'arena Bump) -> Sequence<'arena, Trivia<'arena>> {
        let mut tokens = Vec::new_in(arena);
        std::mem::swap(&mut self.trivia, &mut tokens);

        Sequence::new(
            tokens
                .into_iter()
                .map(|token| match token.kind {
                    TokenKind::Whitespace => Trivia {
                        kind: TriviaKind::WhiteSpace,
                        span: token.span,
                        value: token.value,
                    },
                    TokenKind::HashComment => Trivia {
                        kind: TriviaKind::HashComment,
                        span: token.span,
                        value: token.value,
                    },
                    TokenKind::SingleLineComment => Trivia {
                        kind: TriviaKind::SingleLineComment,
                        span: token.span,
                        value: token.value,
                    },
                    TokenKind::MultiLineComment => Trivia {
                        kind: TriviaKind::MultiLineComment,
                        span: token.span,
                        value: token.value,
                    },
                    TokenKind::DocBlockComment => Trivia {
                        kind: TriviaKind::DocBlockComment,
                        span: token.span,
                        value: token.value,
                    },
                    _ => unreachable!(),
                })
                .collect_in(arena),
        )
    }

    /// Advances the underlying lexer and returns the raw result (including trivia).
    /// Internal use or when trivia needs to be observed. `consume()` is preferred for parsers.
    /// Returns `None` on EOF, `Some(Err)` on lexer error, `Some(Ok)` on success.
    #[inline]
    fn advance(&mut self) -> Option<Result<Token<'arena>, SyntaxError>> {
        match self.fill_buffer(1) {
            Ok(true) => {
                if let Some(token) = self.buffer.pop_front() {
                    self.position = token.span.end();
                    Some(Ok(token))
                } else {
                    None
                }
            }
            Ok(false) => None,
            Err(error) => Some(Err(error)),
        }
    }

    /// Creates a `ParseError` for an unexpected token or EOF.
    /// Internal helper for `consume` and `eat`.
    #[inline]
    fn unexpected(
        &self,
        found: Option<Token<'arena>>,
        expected_one_of: &[TokenKind],
    ) -> ParseError {
        if let Some(token) = found {
            // Found a token, but it was the wrong kind
            ParseError::UnexpectedToken(expected_one_of.to_vec(), token.kind, token.span)
        } else {
            // Reached EOF when expecting specific kinds
            ParseError::UnexpectedEndOfFile(
                expected_one_of.to_vec(),
                self.source_id(),
                self.position,
            )
        }
    }

    /// Fills the token buffer until at least `n` tokens are available, unless the lexer returns EOF.
    ///
    /// Trivia tokens are collected separately and are not stored in the main token buffer.
    ///
    /// # Returns
    ///
    /// - `Ok(true)`: If the buffer was successfully filled with at least `n` tokens.
    /// - `Ok(false)`: If EOF was reached before `n` tokens could be buffered.
    /// - `Err(SyntaxError)`: If the lexer encountered an error.
    #[inline]
    fn fill_buffer(&mut self, n: usize) -> Result<bool, SyntaxError> {
        while self.buffer.len() < n {
            match self.lexer.advance() {
                Some(result) => match result {
                    Ok(token) => {
                        if token.kind.is_trivia() {
                            self.trivia.push(token);
                            continue;
                        }
                        self.buffer.push_back(token);
                    }
                    Err(error) => return Err(error),
                },
                None => return Ok(false),
            }
        }

        Ok(true)
    }
}

impl HasSourceId for TokenCursor<'_, '_> {
    fn source_id(&self) -> sol_source::SourceId {
        self.lexer.source_id()
    }
}
