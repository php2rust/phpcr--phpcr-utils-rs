//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/GenericToken.php

use php2rs_compatibility_tools::value::PhpString;

use super::Token;

/// The tokens that [`GenericScanner`](super::GenericScanner) makes, with
/// their types.
#[derive(Debug)]
pub struct GenericToken;

impl GenericToken {
    /// Spaces and tabs.
    pub const TK_WHITESPACE: i64 = 0;
    /// The end of a line.
    pub const TK_NEWLINE: i64 = 1;
    /// A text in quotation marks, with the marks.
    pub const TK_STRING: i64 = 2;
    /// A comment, with its delimiters.
    pub const TK_COMMENT: i64 = 3;
    /// A word.
    pub const TK_IDENTIFIER: i64 = 4;
    /// A keyword.
    pub const TK_KEYWORD: i64 = 5;
    /// A symbol.
    pub const TK_SYMBOL: i64 = 6;
    /// A character that has no other type.
    pub const TK_UNKNOWN: i64 = 99;

    /// A token whose text form shows the name of its type.
    #[expect(clippy::new_ret_no_self, reason = "a subclass of Token in PHP")]
    pub fn new(r#type: i64, data: impl Into<PhpString>) -> Token {
        Token::generic(r#type, data)
    }

    /// The name of a type.
    pub const fn get_type_name(r#type: i64) -> &'static str {
        match r#type {
            Self::TK_WHITESPACE => "Whitespace",
            Self::TK_NEWLINE => "Newline",
            Self::TK_STRING => "String",
            Self::TK_COMMENT => "Comment",
            Self::TK_IDENTIFIER => "Identifier",
            Self::TK_KEYWORD => "Keyword",
            Self::TK_SYMBOL => "Symbol",
            _ => "Unknown",
        }
    }
}
