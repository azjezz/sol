#[macro_export]
macro_rules! T {
    ("self") => {
        $crate::token::TokenKind::Self_
    };
    ("parent") => {
        $crate::token::TokenKind::Parent
    };
    ("`") => {
        $crate::token::TokenKind::Backtick
    };
    ("<<<") => {
        $crate::token::TokenKind::DocumentStart(_)
    };
    (">>>") => {
        $crate::token::TokenKind::DocumentEnd
    };
    ("from") => {
        $crate::token::TokenKind::From
    };
    ("$") => {
        $crate::token::TokenKind::Dollar
    };
    ("readonly") => {
        $crate::token::TokenKind::Readonly
    };
    ("abstract") => {
        $crate::token::TokenKind::Abstract
    };
    ("&") => {
        $crate::token::TokenKind::Ampersand
    };
    ("&=") => {
        $crate::token::TokenKind::AmpersandEqual
    };
    ("&&") => {
        $crate::token::TokenKind::AmpersandAmpersand
    };
    ("&&=") => {
        $crate::token::TokenKind::AmpersandAmpersandEqual
    };
    ("vec") => {
        $crate::token::TokenKind::Vec
    };
    ("dict") => {
        $crate::token::TokenKind::Dict
    };
    ("->") => {
        $crate::token::TokenKind::MinusGreaterThan
    };
    ("?->") => {
        $crate::token::TokenKind::QuestionMinusGreaterThan
    };
("as") => {
        $crate::token::TokenKind::As
    };
    ("async") => {
        $crate::token::TokenKind::Async
    };
    ("await") => {
        $crate::token::TokenKind::Await
    };
    ("*") => {
        $crate::token::TokenKind::Asterisk
    };
    ("#[") => {
        $crate::token::TokenKind::HashLeftBracket
    };
    ("!") => {
        $crate::token::TokenKind::Bang
    };
    ("!=") => {
        $crate::token::TokenKind::BangEqual
    };
("!==") => {
        $crate::token::TokenKind::BangEqualEqual
    };
    ("<=>") => {
        $crate::token::TokenKind::LessThanEqualGreaterThan
    };
    ("bool") => {
        $crate::token::TokenKind::Bool
    };
    ("break") => {
        $crate::token::TokenKind::Break
    };
    ("^") => {
        $crate::token::TokenKind::Caret
    };
    ("^=") => {
        $crate::token::TokenKind::CaretEqual
    };
    ("catch") => {
        $crate::token::TokenKind::Catch
    };
    ("char") => {
        $crate::token::TokenKind::Char
    };
    ("class") => {
        $crate::token::TokenKind::Class
    };
    ("-=") => {
        $crate::token::TokenKind::MinusEqual
    };
    ("??") => {
        $crate::token::TokenKind::QuestionQuestion
    };
    ("??=") => {
        $crate::token::TokenKind::QuestionQuestionEqual
    };
    ("*=") => {
        $crate::token::TokenKind::AsteriskEqual
    };
    (":") => {
        $crate::token::TokenKind::Colon
    };
    (",") => {
        $crate::token::TokenKind::Comma
    };
    ("// comment") => {
        $crate::token::TokenKind::SingleLineComment
    };
    ("# comment") => {
        $crate::token::TokenKind::HashComment
    };
    ("/* comment */") => {
        $crate::token::TokenKind::MultiLineComment
    };
    ("/** comment */") => {
        $crate::token::TokenKind::DocBlockComment
    };
    ("const") => {
        $crate::token::TokenKind::Const
    };
    ("continue") => {
        $crate::token::TokenKind::Continue
    };
    ("concurrently") => {
        $crate::token::TokenKind::Concurrently
    };
    ("case") => {
        $crate::token::TokenKind::Case
    };
    ("--") => {
        $crate::token::TokenKind::MinusMinus
    };
    ("default") => {
        $crate::token::TokenKind::Default
    };
    ("defer") => {
        $crate::token::TokenKind::Defer
    };
    ("/=") => {
        $crate::token::TokenKind::SlashEqual
    };
    ("do") => {
        $crate::token::TokenKind::Do
    };
(".") => {
        $crate::token::TokenKind::Dot
    };
    (".=") => {
        $crate::token::TokenKind::DotEqual
    };
    ("=>") => {
        $crate::token::TokenKind::EqualGreaterThan
    };
    ("::") => {
        $crate::token::TokenKind::ColonColon
    };
    ("::<") => {
        $crate::token::TokenKind::ColonColonLessThan
    };
    ("==") => {
        $crate::token::TokenKind::EqualEqual
    };
    ("\"") => {
        $crate::token::TokenKind::DoubleQuote
    };
    ("else") => {
        $crate::token::TokenKind::Else
    };
    ("...") => {
        $crate::token::TokenKind::DotDotDot
    };
    ("enum") => {
        $crate::token::TokenKind::Enum
    };
    ("=") => {
        $crate::token::TokenKind::Equal
    };
    ("extends") => {
        $crate::token::TokenKind::Extends
    };
    ("false") => {
        $crate::token::TokenKind::False
    };
    ("final") => {
        $crate::token::TokenKind::Final
    };
    ("finally") => {
        $crate::token::TokenKind::Finally
    };
    ("float") => {
        $crate::token::TokenKind::Float
    };
    ("fn") => {
        $crate::token::TokenKind::Fn
    };
    ("for") => {
        $crate::token::TokenKind::For
    };
    ("foreach") => {
        $crate::token::TokenKind::Foreach
    };
    ("\\Fully\\Qualified\\Identifier") => {
        $crate::token::TokenKind::FullyQualifiedIdentifier
    };
    ("function") => {
        $crate::token::TokenKind::Function
    };
    (">") => {
        $crate::token::TokenKind::GreaterThan
    };
    (">=") => {
        $crate::token::TokenKind::GreaterThanEqual
    };
    ("Identifier") => {
        $crate::token::TokenKind::Identifier
    };
    ("if") => {
        $crate::token::TokenKind::If
    };
    ("implements") => {
        $crate::token::TokenKind::Implements
    };
    ("++") => {
        $crate::token::TokenKind::PlusPlus
    };
    ("instanceof") => {
        $crate::token::TokenKind::Instanceof
    };
    ("int") => {
        $crate::token::TokenKind::Int
    };
    ("interface") => {
        $crate::token::TokenKind::Interface
    };
    ("is") => {
        $crate::token::TokenKind::Is
    };
    ("{") => {
        $crate::token::TokenKind::LeftBrace
    };
    ("[") => {
        $crate::token::TokenKind::LeftBracket
    };
    ("(") => {
        $crate::token::TokenKind::LeftParenthesis
    };
    (")") => {
        $crate::token::TokenKind::RightParenthesis
    };
    ("<<") => {
        $crate::token::TokenKind::LeftShift
    };
    ("<<=") => {
        $crate::token::TokenKind::LeftShiftEqual
    };
    (">>") => {
        $crate::token::TokenKind::RightShift
    };
    (">>=") => {
        $crate::token::TokenKind::RightShiftEqual
    };
    ("<") => {
        $crate::token::TokenKind::LessThan
    };
    ("<=") => {
        $crate::token::TokenKind::LessThanEqual
    };
    ("match") => {
        $crate::token::TokenKind::Match
    };
    ("-") => {
        $crate::token::TokenKind::Minus
    };
    ("mixed") => {
        $crate::token::TokenKind::Mixed
    };
    ("namespace") => {
        $crate::token::TokenKind::Namespace
    };
    ("\\") => {
        $crate::token::TokenKind::NamespaceSeparator
    };
    ("never") => {
        $crate::token::TokenKind::Never
    };
    ("new") => {
        $crate::token::TokenKind::New
    };
    ("null") => {
        $crate::token::TokenKind::Null
    };
    ("%") => {
        $crate::token::TokenKind::Percent
    };
    ("%=") => {
        $crate::token::TokenKind::PercentEqual
    };
    ("|") => {
        $crate::token::TokenKind::Pipe
    };
    ("|=") => {
        $crate::token::TokenKind::PipeEqual
    };
    ("+") => {
        $crate::token::TokenKind::Plus
    };
    ("+=") => {
        $crate::token::TokenKind::PlusEqual
    };
    ("**") => {
        $crate::token::TokenKind::AsteriskAsterisk
    };
    ("**=") => {
        $crate::token::TokenKind::AsteriskAsteriskEqual
    };
    ("private") => {
        $crate::token::TokenKind::Private
    };
    ("protected") => {
        $crate::token::TokenKind::Protected
    };
    ("public") => {
        $crate::token::TokenKind::Public
    };
    ("Qualified\\Identifier") => {
        $crate::token::TokenKind::QualifiedIdentifier
    };
    ("?") => {
        $crate::token::TokenKind::Question
    };
    ("return") => {
        $crate::token::TokenKind::Return
    };
    ("}") => {
        $crate::token::TokenKind::RightBrace
    };
    ("]") => {
        $crate::token::TokenKind::RightBracket
    };
    (";") => {
        $crate::token::TokenKind::Semicolon
    };
    ("/") => {
        $crate::token::TokenKind::Slash
    };
    ("spawn") => {
        $crate::token::TokenKind::Spawn
    };
    ("static") => {
        $crate::token::TokenKind::Static
    };
    ("string") => {
        $crate::token::TokenKind::String
    };
    ("throw") => {
        $crate::token::TokenKind::Throw
    };
    ("===") => {
        $crate::token::TokenKind::EqualEqualEqual
    };
    ("true") => {
        $crate::token::TokenKind::True
    };
    ("try") => {
        $crate::token::TokenKind::Try
    };
    ("uint") => {
        $crate::token::TokenKind::Uint
    };
    ("use") => {
        $crate::token::TokenKind::Use
    };
    ("$variable") => {
        $crate::token::TokenKind::Variable
    };
    ("void") => {
        $crate::token::TokenKind::Void
    };
    ("yield") => {
        $crate::token::TokenKind::Yield
    };
    ("where") => {
        $crate::token::TokenKind::Where
    };
    ("while") => {
        $crate::token::TokenKind::While
    };
    ("~") => {
        $crate::token::TokenKind::Tilde
    };
    ("||") => {
        $crate::token::TokenKind::PipePipe
    };
    ("|>") => {
        $crate::token::TokenKind::PipeGreaterThan
    };
    ($name:ident) => {
        $crate::token::TokenKind::$name
    };
    ($first:tt | $($rest:tt)+) => {
        $crate::T![$first] | $crate::T![$($rest)+]
    };
    ($($kind:tt),+ $(,)?) => {
        &[$($crate::T![$kind]),+]
    };
}
