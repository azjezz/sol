use serde::Serialize;
use strum::Display;

use sol_span::Span;

use crate::T;

pub mod macros;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
pub enum Associativity {
    NonAssociative,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
pub enum Precedence {
    Lowest,
    YieldFrom,
    Yield,
    Assignment,
    ElvisOrConditional,
    NullCoalesce,
    Or,
    And,
    BitwiseOr,
    BitwiseXor,
    BitwiseAnd,
    Equality,
    Comparison,
    Pipe,
    Concat,
    BitShift,
    AddSub,
    MulDivMod,
    Unary,
    Instanceof,
    Pow,
    Clone,
    IncDec,
    CallDim,
    New,
    ArrayDim,
    ObjectAccess,
    Highest,
}

pub trait GetPrecedence {
    fn precedence(&self) -> Precedence;
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord, Display)]
#[serde(tag = "type", content = "value")]
pub enum TokenKind {
    Whitespace,               // ` `
    Self_,                    // `self`
    Parent,                   // `parent`
    From,                     // `from`
    Dollar,                   // `$`
    Readonly,                 // `readonly`
    Abstract,                 // `abstract`
    Ampersand,                // `&`
    AmpersandEqual,           // `&=`
    AmpersandAmpersand,       // `&&`
    AmpersandAmpersandEqual,  // `&&=`
    Vec,                      // `vec`
    Dict,                     // `dict`
    MinusGreaterThan,         // `->`
    QuestionMinusGreaterThan, // `?->`
    As,                       // `as`
    Async,                    // `async`
    Await,                    // `await`
    Asterisk,                 // `*`
    HashLeftBracket,          // `#[`
    Bang,                     // `!`
    BangEqual,                // `!=`
    BangEqualEqual,           // `!==`
    LessThanEqualGreaterThan, // `<=>`
    Bool,                     // `bool`
    Break,                    // `break`
    Caret,                    // `^`
    CaretEqual,               // `^=`
    Catch,                    // `catch`
    Class,                    // `class`
    MinusEqual,               // `-=`
    QuestionQuestion,         // `??`
    QuestionQuestionEqual,    // `??=`
    AsteriskEqual,            // `*=`
    Colon,                    // `:`
    Comma,                    // `,`
    SingleLineComment,        // `// comment`
    HashComment,              // `# comment`
    MultiLineComment,         // `/* comment */`
    DocBlockComment,          // `/** comment */`
    Const,                    // `const`
    PartialLiteralString,     // `"string` or `'string`, missing closing quote
    LiteralString,            // `"string"` or `'string'`
    Continue,                 // `continue`
    Concurrently,             // `concurrently`
    Case,                     // `case`
    Char,                     // `char`
    MinusMinus,               // `--`
    Default,                  // `default`
    Defer,                    // `defer`
    SlashEqual,               // `/=`
    Do,                       // `do`
    Dot,                      // `.`
    DotEqual,                 // `.=`
    EqualGreaterThan,         // `=>`
    ColonColon,               // `::`
    ColonColonLessThan,       // `::<`
    EqualEqual,               // `==`
    Else,                     // `else`
    DotDotDot,                // `...`
    Enum,                     // `enum`
    Equal,                    // `=`
    Extends,                  // `extends`
    False,                    // `false`
    Final,                    // `final`
    Finally,                  // `finally`
    Float,                    // `float`
    LiteralFloat,             // `1.0`
    Fn,                       // `fn`
    For,                      // `for`
    Foreach,                  // `foreach`
    FullyQualifiedIdentifier, // `\Namespace\Class`
    Function,                 // `function`
    GreaterThan,              // `>`
    GreaterThanEqual,         // `>=`
    Identifier,               // `name`
    If,                       // `if`
    Implements,               // `implements`
    PlusPlus,                 // `++`
    Instanceof,               // `instanceof`
    Int,                      // `int`
    LiteralInteger,           // `1`
    Interface,                // `interface`
    Is,                       // `is`
    LeftBrace,                // `{`
    LeftBracket,              // `[`
    LeftParenthesis,          // `(`
    LeftShift,                // `<<`
    LeftShiftEqual,           // `<<=`
    RightShift,               // `>>`
    RightShiftEqual,          // `>>=`
    LessThan,                 // `<`
    LessThanEqual,            // `<=`
    Match,                    // `match`
    Minus,                    // `-`
    Mixed,                    // `mixed`
    Namespace,                // `namespace`
    NamespaceSeparator,       // `\`
    Never,                    // `never`
    New,                      // `new`
    Null,                     // `null`
    Percent,                  // `%`
    PercentEqual,             // `%=`
    Pipe,                     // `|`
    PipeEqual,                // `|=`
    Plus,                     // `+`
    PlusEqual,                // `+=`
    AsteriskAsterisk,         // `**`
    AsteriskAsteriskEqual,    // `**=`
    Private,                  // `private`
    Protected,                // `protected`
    Public,                   // `public`
    QualifiedIdentifier,      // `Namespace\Class`
    Question,                 // `?`
    Return,                   // `return`
    RightBrace,               // `}`
    RightBracket,             // `]`
    RightParenthesis,         // `)`
    Semicolon,                // `;`
    Slash,                    // `/`
    Spawn,                    // `spawn`
    Static,                   // `static`
    String,                   // `string`
    Throw,                    // `throw`
    EqualEqualEqual,          // `===`
    True,                     // `true`
    Try,                      // `try`
    Uint,                     // `uint`
    Use,                      // `use`
    Variable,                 // `$name`
    Void,                     // `void`
    Yield,                    // `yield`
    Where,                    // `where`
    While,                    // `while`
    Tilde,                    // `~`
    PipePipe,                 // `||`
    PipeGreaterThan,          // `|>`
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, PartialOrd, Ord)]
pub struct Token<'arena> {
    pub kind: TokenKind,
    pub value: &'arena str,
    pub span: Span,
}

impl Precedence {
    #[inline]
    pub const fn infix(kind: &TokenKind) -> Precedence {
        match kind {
            T!["**"] => Precedence::Pow,
            T!["instanceof"] => Precedence::Instanceof,
            T!["*" | "/" | "%"] => Precedence::MulDivMod,
            T!["+" | "-"] => Precedence::AddSub,
            T!["<<"] | T![">>"] => Precedence::BitShift,
            T!["."] => Precedence::Concat,
            T!["<" | "<=" | ">" | ">="] => Precedence::Comparison,
            T!["==" | "!=" | "===" | "!==" | "<=>"] => Precedence::Equality,
            T!["&"] => Precedence::BitwiseAnd,
            T!["^"] => Precedence::BitwiseXor,
            T!["|"] => Precedence::BitwiseOr,
            T!["&&"] => Precedence::And,
            T!["||"] => Precedence::Or,
            T!["??"] => Precedence::NullCoalesce,
            T!["?"] => Precedence::ElvisOrConditional,
            T!["="
                | "+="
                | "-="
                | "*="
                | "**="
                | "/="
                | ".="
                | "&&="
                | "??="
                | "%="
                | "&="
                | "|="
                | "^="
                | "<<="
                | ">>="] => Precedence::Assignment,
            T!["yield"] => Precedence::Yield,
            T!["|>"] => Precedence::Pipe,
            _ => Precedence::Lowest,
        }
    }

    #[inline]
    pub const fn postfix(kind: &TokenKind) -> Self {
        match kind {
            T!["++" | "--"] => Self::IncDec,
            T!["("] => Self::CallDim,
            T!["["] => Self::ArrayDim,
            T!["->" | "?->" | "::"] => Self::ObjectAccess,
            _ => Self::Lowest,
        }
    }

    #[inline]
    pub const fn associativity(&self) -> Option<Associativity> {
        Some(match self {
            Self::MulDivMod
            | Self::AddSub
            | Self::Concat
            | Self::BitShift
            | Self::BitwiseAnd
            | Self::BitwiseOr
            | Self::BitwiseXor
            | Self::And
            | Self::Or
            | Self::Pipe
            | Self::ElvisOrConditional
            | Self::ObjectAccess => Associativity::Left,
            Self::Pow | Self::NullCoalesce | Self::Assignment | Self::Unary | Self::New => {
                Associativity::Right
            }
            Self::Equality | Self::Comparison | Self::Instanceof => Associativity::NonAssociative,
            _ => return None,
        })
    }

    #[inline]
    pub const fn is_associative(&self) -> bool {
        self.associativity().is_some()
    }

    #[inline]
    pub const fn is_right_associative(&self) -> bool {
        matches!(self.associativity(), Some(Associativity::Right))
    }

    #[inline]
    pub const fn is_left_associative(&self) -> bool {
        matches!(self.associativity(), Some(Associativity::Left))
    }

    #[inline]
    pub const fn is_non_associative(&self) -> bool {
        matches!(self.associativity(), Some(Associativity::NonAssociative))
    }
}

impl TokenKind {
    #[inline]
    pub const fn is_keyword(&self) -> bool {
        matches!(
            self,
            TokenKind::From
                | TokenKind::Readonly
                | TokenKind::Match
                | TokenKind::Abstract
                | TokenKind::Vec
                | TokenKind::Dict
                | TokenKind::As
                | TokenKind::Async
                | TokenKind::Await
                | TokenKind::Bool
                | TokenKind::Break
                | TokenKind::Catch
                | TokenKind::Char
                | TokenKind::Class
                | TokenKind::Continue
                | TokenKind::Concurrently
                | TokenKind::Case
                | TokenKind::Const
                | TokenKind::Default
                | TokenKind::Defer
                | TokenKind::Do
                | TokenKind::Else
                | TokenKind::Enum
                | TokenKind::Extends
                | TokenKind::False
                | TokenKind::Finally
                | TokenKind::Final
                | TokenKind::Float
                | TokenKind::Fn
                | TokenKind::Foreach
                | TokenKind::For
                | TokenKind::Function
                | TokenKind::If
                | TokenKind::Implements
                | TokenKind::Interface
                | TokenKind::Instanceof
                | TokenKind::Int
                | TokenKind::Is
                | TokenKind::Mixed
                | TokenKind::Namespace
                | TokenKind::Never
                | TokenKind::New
                | TokenKind::Null
                | TokenKind::Private
                | TokenKind::Protected
                | TokenKind::Public
                | TokenKind::Return
                | TokenKind::Spawn
                | TokenKind::Static
                | TokenKind::String
                | TokenKind::Throw
                | TokenKind::True
                | TokenKind::Try
                | TokenKind::Uint
                | TokenKind::Use
                | TokenKind::Void
                | TokenKind::Yield
                | TokenKind::Where
                | TokenKind::While
                | TokenKind::Self_
                | TokenKind::Parent
        )
    }

    #[inline]
    pub const fn is_infix(&self) -> bool {
        matches!(
            self,
            T!["**"
                | ">>="
                | "<<="
                | "^="
                | "&="
                | "|="
                | "%="
                | "**="
                | "<=>"
                | "<<"
                | ">>"
                | "&"
                | "|"
                | "^"
                | "%"
                | "instanceof"
                | "*"
                | "/"
                | "+"
                | "-"
                | "."
                | "<"
                | ">"
                | "<="
                | ">="
                | "=="
                | "==="
                | "!="
                | "!=="
                | "?"
                | "&&"
                | "||"
                | "="
                | "+="
                | "-="
                | ".="
                | "??="
                | "/="
                | "*="
                | "??"
                | "|>"]
        )
    }

    #[inline]
    pub const fn is_postfix(&self) -> bool {
        matches!(
            self,
            T!["++" | "--" | "(" | "[" | "->" | "?->" | "::" | "::<"]
        )
    }

    #[inline]
    pub const fn is_visibility_modifier(&self) -> bool {
        matches!(self, T!["public" | "protected" | "private"])
    }

    #[inline]
    pub const fn is_modifier(&self) -> bool {
        matches!(
            self,
            T!["public" | "protected" | "private" | "static" | "final" | "abstract" | "readonly"]
        )
    }

    #[inline]
    pub const fn is_identifier_maybe_soft_reserved(&self) -> bool {
        if let TokenKind::Identifier = self {
            true
        } else {
            self.is_soft_reserved_identifier()
        }
    }

    #[inline]
    pub const fn is_identifier_maybe_reserved(&self) -> bool {
        if let TokenKind::Identifier = self {
            true
        } else {
            self.is_reserved_identifier()
        }
    }

    #[inline]
    pub const fn is_soft_reserved_identifier(&self) -> bool {
        matches!(
            self,
            T!["parent"
                | "self"
                | "true"
                | "false"
                | "null"
                | "enum"
                | "from"
                | "readonly"
                | "match"]
        )
    }

    #[inline]
    pub const fn is_reserved_identifier(&self) -> bool {
        if self.is_soft_reserved_identifier() {
            return true;
        }

        matches!(
            self,
            T!["static"
                | "abstract"
                | "final"
                | "for"
                | "private"
                | "protected"
                | "public"
                | "instanceof"
                | "new"
                | "if"
                | "else"
                | "do"
                | "while"
                | "foreach"
                | "as"
                | "async"
                | "await"
                | "bool"
                | "char"
                | "float"
                | "int"
                | "is"
                | "mixed"
                | "never"
                | "string"
                | "uint"
                | "void"
                | "where"
                | "try"
                | "catch"
                | "finally"
                | "throw"
                | "use"
                | "continue"
                | "concurrently"
                | "case"
                | "function"
                | "const"
                | "return"
                | "yield"
                | "default"
                | "break"
                | "dict"
                | "vec"
                | "extends"
                | "implements"
                | "namespace"
                | "interface"
                | "class"
                | "fn"
                | "match"]
        )
    }

    #[inline]
    pub const fn is_literal(&self) -> bool {
        matches!(
            self,
            T!["true"
                | "false"
                | "null"
                | LiteralFloat
                | LiteralInteger
                | LiteralString
                | PartialLiteralString]
        )
    }

    #[inline]
    pub const fn is_unary_prefix(&self) -> bool {
        matches!(self, T!["!" | "~" | "-" | "+" | "++" | "--" | "&"])
    }

    #[inline]
    pub const fn is_trivia(&self) -> bool {
        matches!(
            self,
            T![SingleLineComment | MultiLineComment | DocBlockComment | HashComment | Whitespace]
        )
    }

    #[inline]
    pub const fn is_comment(&self) -> bool {
        matches!(
            self,
            T![SingleLineComment | MultiLineComment | DocBlockComment | HashComment]
        )
    }

    #[inline]
    pub const fn is_comma(&self) -> bool {
        matches!(self, T![","])
    }
}

impl<'arena> Token<'arena> {
    pub const fn new(kind: TokenKind, value: &'arena str, span: Span) -> Self {
        Self { kind, value, span }
    }
}

impl<'arena> std::fmt::Display for Token<'arena> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}({})", self.kind, self.value)
    }
}
