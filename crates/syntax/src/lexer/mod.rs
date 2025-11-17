use std::fmt::Debug;

use bumpalo::Bump;

use sol_source::HasSourceId;
use sol_source::SourceId;
use sol_span::Span;

use crate::error::SyntaxError;
use crate::float_exponent;
use crate::float_separator;
use crate::lexer::input::Input;
use crate::lexer::internal::utils::NumberKind;
use crate::number_separator;
use crate::number_sign;
use crate::part_of_identifier;
use crate::start_of_binary_number;
use crate::start_of_float_number;
use crate::start_of_hexadecimal_number;
use crate::start_of_identifier;
use crate::start_of_number;
use crate::start_of_octal_number;
use crate::start_of_octal_or_float_number;
use crate::token::Token;
use crate::token::TokenKind;

pub mod input;
pub mod token_cursor;

mod internal;

pub use token_cursor::TokenCursor;

#[derive(Debug)]
pub struct Lexer<'input, 'arena> {
    arena: &'arena Bump,
    input: Input<'input>,
}

impl<'input, 'arena> Lexer<'input, 'arena> {
    /// Creates a new `Lexer` instance.
    ///
    /// # Parameters
    ///
    /// - `arena`: The arena to use for allocating tokens.
    /// - `input`: The input source code to tokenize.
    ///
    /// # Returns
    ///
    /// A new `Lexer` instance that reads from the provided byte slice.
    pub fn new(arena: &'arena Bump, input: Input<'input>) -> Lexer<'input, 'arena> {
        Lexer { arena, input }
    }

    /// Check if the lexer has reached the end of the input.
    ///
    /// If this method returns `true`, the lexer will not produce any more tokens.
    pub fn has_reached_eof(&self) -> bool {
        self.input.has_reached_eof()
    }

    /// Get the current position of the lexer in the input source code.
    pub fn get_position(&self) -> u32 {
        self.input.current_position()
    }

    /// Tokenizes the next input from the source code.
    ///
    /// This method reads from the input and produces the next [`Token`] based on the current [`LexerMode`].
    /// It handles various lexical elements such as script code, strings with interpolation,
    /// comments, and different Sol-specific constructs.
    ///
    /// # Returns
    ///
    /// - `Some(Ok(Token))` if a token was successfully parsed.
    /// - `Some(Err(SyntaxError))` if a syntax error occurred while parsing the next token.
    /// - `None` if the end of the input has been reached.
    ///
    /// # Notes
    ///
    /// - It efficiently handles tokenization by consuming input based on patterns specific to Sol syntax.
    /// - The lexer supports complex features like string interpolation and different numeric formats.
    ///
    /// # Errors
    ///
    /// Returns `Some(Err(SyntaxError))` in cases such as:
    ///
    /// - Unrecognized tokens that do not match any known Sol syntax.
    /// - Unexpected tokens in a given context, such as an unexpected end of string.
    ///
    /// # Panics
    ///
    /// This method should not panic under normal operation. If it does, it indicates a bug in the lexer implementation.
    ///
    /// # See Also
    ///
    /// - [`Token`]: Represents a lexical token with its kind, value, and span.
    /// - [`SyntaxError`]: Represents errors that can occur during lexing.
    #[inline]
    pub fn advance(&mut self) -> Option<Result<Token<'arena>, SyntaxError>> {
        if self.input.has_reached_eof() {
            return None;
        }

        let start = self.input.current_position();
        let whitespaces = self.input.consume_whitespaces();
        if !whitespaces.is_empty() {
            let str = match str::from_utf8(whitespaces) {
                Ok(s) => s,
                Err(_) => {
                    return Some(Err(SyntaxError::InvalidUtf8(self.source_id(), start)));
                }
            };

            return Some(Ok(Token {
                kind: TokenKind::Whitespace,
                value: self.arena.alloc_str(str),
                span: Span::new(self.source_id(), start, self.input.current_position()),
            }));
        }

        let (token_kind, len) = match self.input.read(3) {
            [b'!', b'=', b'='] => (TokenKind::BangEqualEqual, 3),
            [b'?', b'?', b'='] => (TokenKind::QuestionQuestionEqual, 3),
            [b'?', b'-', b'>'] => (TokenKind::QuestionMinusGreaterThan, 3),
            [b'=', b'=', b'='] => (TokenKind::EqualEqualEqual, 3),
            [b'.', b'.', b'.'] => (TokenKind::DotDotDot, 3),
            [b'<', b'=', b'>'] => (TokenKind::LessThanEqualGreaterThan, 3),
            [b'<', b'<', b'='] => (TokenKind::LeftShiftEqual, 3),
            [b'>', b'>', b'='] => (TokenKind::RightShiftEqual, 3),
            [b'*', b'*', b'='] => (TokenKind::AsteriskAsteriskEqual, 3),
            [b':', b':', b'<'] => (TokenKind::ColonColonLessThan, 3),
            [b'!', b'=', ..] => (TokenKind::BangEqual, 2),
            [b'&', b'&', ..] => (TokenKind::AmpersandAmpersand, 2),
            [b'&', b'=', ..] => (TokenKind::AmpersandEqual, 2),
            [b'.', b'=', ..] => (TokenKind::DotEqual, 2),
            [b'?', b'?', ..] => (TokenKind::QuestionQuestion, 2),
            [b'=', b'>', ..] => (TokenKind::EqualGreaterThan, 2),
            [b'=', b'=', ..] => (TokenKind::EqualEqual, 2),
            [b'+', b'+', ..] => (TokenKind::PlusPlus, 2),
            [b'+', b'=', ..] => (TokenKind::PlusEqual, 2),
            [b'%', b'=', ..] => (TokenKind::PercentEqual, 2),
            [b'-', b'-', ..] => (TokenKind::MinusMinus, 2),
            [b'-', b'>', ..] => (TokenKind::MinusGreaterThan, 2),
            [b'-', b'=', ..] => (TokenKind::MinusEqual, 2),
            [b'<', b'<', ..] => (TokenKind::LeftShift, 2),
            [b'<', b'=', ..] => (TokenKind::LessThanEqual, 2),
            [b'>', b'>', ..] => (TokenKind::RightShift, 2),
            [b'>', b'=', ..] => (TokenKind::GreaterThanEqual, 2),
            [b':', b':', ..] => (TokenKind::ColonColon, 2),
            [b'#', b'[', ..] => (TokenKind::HashLeftBracket, 2),
            [b'|', b'=', ..] => (TokenKind::PipeEqual, 2),
            [b'|', b'|', ..] => (TokenKind::PipePipe, 2),
            [b'/', b'=', ..] => (TokenKind::SlashEqual, 2),
            [b'^', b'=', ..] => (TokenKind::CaretEqual, 2),
            [b'*', b'*', ..] => (TokenKind::AsteriskAsterisk, 2),
            [b'*', b'=', ..] => (TokenKind::AsteriskEqual, 2),
            [b'|', b'>', ..] => (TokenKind::PipeGreaterThan, 2),
            [b'/', b'/', ..] => {
                let mut length = 2;
                loop {
                    match self.input.peek(length, 3) {
                        [b'\n' | b'\r', ..] | [] => {
                            break;
                        }
                        [_, ..] => {
                            length += 1;
                        }
                    }
                }

                (TokenKind::SingleLineComment, length)
            }
            [b'/', b'*', asterisk] => {
                let mut length = 2;
                let mut is_multiline = false;
                let mut terminated = false;
                loop {
                    match self.input.peek(length, 2) {
                        [b'*', b'/'] => {
                            if length == 2 {
                                is_multiline = true;
                            }

                            length += 2;

                            terminated = true;
                            break;
                        }
                        [_, ..] => {
                            length += 1;
                        }
                        [] => {
                            break;
                        }
                    }
                }

                if !terminated {
                    self.input.consume(length);

                    return Some(Err(SyntaxError::UnexpectedEndOfFile(
                        self.source_id(),
                        self.input.current_position(),
                    )));
                }

                if !is_multiline && asterisk == &b'*' {
                    (TokenKind::DocBlockComment, length)
                } else {
                    (TokenKind::MultiLineComment, length)
                }
            }
            [b'\\', start_of_identifier!(), ..] => {
                let mut length = 2;
                let mut last_was_slash = false;
                loop {
                    match self.input.peek(length, 1) {
                        [start_of_identifier!(), ..] if last_was_slash => {
                            length += 1;
                            last_was_slash = false;
                        }
                        [part_of_identifier!(), ..] if !last_was_slash => {
                            length += 1;
                        }
                        [b'\\', ..] => {
                            if last_was_slash {
                                length -= 1;

                                break;
                            }

                            length += 1;
                            last_was_slash = true;
                        }
                        _ => {
                            break;
                        }
                    }
                }

                if last_was_slash {
                    length -= 1;
                }

                (TokenKind::FullyQualifiedIdentifier, length)
            }
            [b'$', start_of_identifier!(), ..] => {
                let mut length = 2;
                while let [part_of_identifier!(), ..] = self.input.peek(length, 1) {
                    length += 1;
                }

                (TokenKind::Variable, length)
            }
            [b'$', ..] => (TokenKind::Dollar, 1),
            [b'!', ..] => (TokenKind::Bang, 1),
            [b'&', ..] => (TokenKind::Ampersand, 1),
            [b'?', ..] => (TokenKind::Question, 1),
            [b'=', ..] => (TokenKind::Equal, 1),
            [b')', ..] => (TokenKind::RightParenthesis, 1),
            [b';', ..] => (TokenKind::Semicolon, 1),
            [b'+', ..] => (TokenKind::Plus, 1),
            [b'%', ..] => (TokenKind::Percent, 1),
            [b'-', ..] => (TokenKind::Minus, 1),
            [b'<', ..] => (TokenKind::LessThan, 1),
            [b'>', ..] => (TokenKind::GreaterThan, 1),
            [b',', ..] => (TokenKind::Comma, 1),
            [b'[', ..] => (TokenKind::LeftBracket, 1),
            [b']', ..] => (TokenKind::RightBracket, 1),
            [b'{', ..] => (TokenKind::LeftBrace, 1),
            [b'}', ..] => (TokenKind::RightBrace, 1),
            [b':', ..] => (TokenKind::Colon, 1),
            [b'~', ..] => (TokenKind::Tilde, 1),
            [b'|', ..] => (TokenKind::Pipe, 1),
            [b'^', ..] => (TokenKind::Caret, 1),
            [b'*', ..] => (TokenKind::Asterisk, 1),
            [b'/', ..] => (TokenKind::Slash, 1),
            [quote @ b'\'' | quote @ b'"', ..] => read_literal_string(&self.input, quote),
            [b'(', ..] => (TokenKind::LeftParenthesis, 1),
            [b'#', ..] => {
                let mut length = 1;
                loop {
                    match self.input.peek(length, 3) {
                        [b'\n' | b'\r', ..] | [] => {
                            break;
                        }
                        [_, ..] => {
                            length += 1;
                        }
                    }
                }

                (TokenKind::HashComment, length)
            }
            [b'\\', ..] => (TokenKind::NamespaceSeparator, 1),
            [start_of_identifier!(), ..] => 'identifier: {
                let mut length = 1;
                let mut ended_with_slash = false;
                loop {
                    match self.input.peek(length, 2) {
                        [part_of_identifier!(), ..] => {
                            length += 1;
                        }
                        [b'\\', start_of_identifier!(), ..] => {
                            ended_with_slash = true;
                            break;
                        }
                        _ => {
                            break;
                        }
                    }
                }

                if !ended_with_slash {
                    for (value, kind) in internal::consts::KEYWORD_TYPES {
                        if value.len() != length {
                            continue;
                        }

                        if self.input.is_at(value, true) {
                            break 'identifier (kind, value.len());
                        }
                    }
                }

                let mut slashes = 0;
                let mut last_was_slash = false;
                loop {
                    match self.input.peek(length, 1) {
                        [start_of_identifier!(), ..] if last_was_slash => {
                            length += 1;
                            last_was_slash = false;
                        }
                        [part_of_identifier!(), ..] if !last_was_slash => {
                            length += 1;
                        }
                        [b'\\', ..] => {
                            if !last_was_slash {
                                length += 1;
                                slashes += 1;
                                last_was_slash = true;
                            } else {
                                length -= 1;
                                slashes -= 1;
                                last_was_slash = false;

                                break;
                            }
                        }
                        _ => {
                            break;
                        }
                    }
                }

                if last_was_slash {
                    length -= 1;
                    slashes -= 1;
                }

                if slashes > 0 {
                    (TokenKind::QualifiedIdentifier, length)
                } else {
                    (TokenKind::Identifier, length)
                }
            }
            [b'.', start_of_number!(), ..] => {
                let mut length = read_digits_of_base(&self.input, 2, 10);
                if let float_exponent!() = self.input.peek(length, 1) {
                    length += 1;
                    if let number_sign!() = self.input.peek(length, 1) {
                        length += 1;
                    }

                    length = read_digits_of_base(&self.input, length, 10);
                }

                (TokenKind::LiteralFloat, length)
            }
            [start_of_number!(), ..] => 'number: {
                let mut length = 1;

                let (base, kind): (u8, NumberKind) = match self.input.read(3) {
                    start_of_binary_number!() => {
                        length += 1;

                        (2, NumberKind::Integer)
                    }
                    start_of_octal_number!() => {
                        length += 1;

                        (8, NumberKind::Integer)
                    }
                    start_of_hexadecimal_number!() => {
                        length += 1;

                        (16, NumberKind::Integer)
                    }
                    start_of_octal_or_float_number!() => (10, NumberKind::OctalOrFloat),
                    start_of_float_number!() => (10, NumberKind::Float),
                    _ => (10, NumberKind::IntegerOrFloat),
                };

                if kind != NumberKind::Float {
                    length = read_digits_of_base(&self.input, length, base);

                    if kind == NumberKind::Integer {
                        break 'number (TokenKind::LiteralInteger, length);
                    }
                }

                let is_float = matches!(self.input.peek(length, 3), float_separator!());

                if !is_float {
                    break 'number (TokenKind::LiteralInteger, length);
                }

                if let [b'.'] = self.input.peek(length, 1) {
                    length += 1;
                    length = read_digits_of_base(&self.input, length, 10);
                }

                if let float_exponent!() = self.input.peek(length, 1) {
                    length += 1;
                    if let number_sign!() = self.input.peek(length, 1) {
                        length += 1;
                    }

                    length = read_digits_of_base(&self.input, length, 10);
                }

                (TokenKind::LiteralFloat, length)
            }
            [b'.', ..] => (TokenKind::Dot, 1),
            [unknown_byte, ..] => {
                return Some(Err(SyntaxError::UnrecognizedToken(
                    self.source_id(),
                    *unknown_byte,
                    self.input.current_position(),
                )));
            }
            [] => {
                // we check for EOF before entering scripting section,
                // so this should be unreachable.
                unreachable!()
            }
        };

        let str = match str::from_utf8(self.input.consume(len)) {
            Ok(s) => s,
            Err(_) => {
                return Some(Err(SyntaxError::InvalidUtf8(self.source_id(), start)));
            }
        };

        Some(Ok(Token {
            kind: token_kind,
            value: self.arena.alloc_str(str),
            span: Span::new(self.source_id(), start, self.input.current_position()),
        }))
    }
}

impl HasSourceId for Lexer<'_, '_> {
    #[inline]
    fn source_id(&self) -> SourceId {
        self.input.source_id()
    }
}

#[inline]
fn read_digits_of_base(input: &Input, offset: usize, base: u8) -> usize {
    if base == 16 {
        read_digits_with(input, offset, u8::is_ascii_hexdigit)
    } else {
        let max = b'0' + base;
        read_digits_with(input, offset, |b| b >= &b'0' && b < &max)
    }
}

#[inline]
fn read_digits_with<F: Fn(&u8) -> bool>(input: &Input, offset: usize, is_digit: F) -> usize {
    let bytes = input.bytes;
    let total = input.length;
    let start = input.offset;
    let mut pos = start + offset;

    while pos < total {
        let current = bytes[pos];
        if is_digit(&current) {
            pos += 1;
        } else if pos + 1 < total && bytes[pos] == number_separator!() && is_digit(&bytes[pos + 1])
        {
            pos += 2;
        } else {
            break;
        }
    }

    pos - start
}

#[inline]
fn read_literal_string(input: &Input, quote: &u8) -> (TokenKind, usize) {
    let total = input.len();
    let start = input.current_offset();
    let mut length = 1; // We assume the opening quote is already consumed.
    let mut last_was_backslash = false;
    let mut partial = false;

    loop {
        let pos = start + length;
        if pos >= total {
            // Reached EOF before closing quote.
            partial = true;
            break;
        }

        let byte = input.read_at(pos);
        if *byte == b'\\' {
            // Toggle the backslash flag.
            last_was_backslash = !last_was_backslash;
            length += 1;
        } else {
            // If we see the closing quote and the previous byte was not an escape.
            if *byte == *quote && !last_was_backslash {
                length += 1; // Include the closing quote.
                break;
            }
            length += 1;
            last_was_backslash = false;
        }
    }

    if partial {
        (TokenKind::PartialLiteralString, length)
    } else {
        (TokenKind::LiteralString, length)
    }
}
