//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/Token.php

use std::fmt;

use php2rs_compatibility_tools::value::PhpString;

use super::GenericToken;

/// A piece of a text: its type, its bytes, and where it is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Token {
    r#type: i64,
    data: PhpString,
    line: i64,
    row: i64,
    generic: bool,
}

impl Token {
    /// A token at line 0, row 0.
    pub fn new(r#type: i64, data: impl Into<PhpString>) -> Self {
        Self {
            r#type,
            data: data.into(),
            ..Self::default()
        }
    }

    /// `new GenericToken($type, $data)`.
    pub(super) fn generic(r#type: i64, data: impl Into<PhpString>) -> Self {
        Self {
            generic: true,
            ..Self::new(r#type, data)
        }
    }

    /// The bytes of the token.
    pub const fn get_data(&self) -> &PhpString {
        &self.data
    }

    /// The type of the token.
    pub const fn get_type(&self) -> i64 {
        self.r#type
    }

    /// Set the line where the token is.
    pub const fn set_line(&mut self, line: i64) {
        self.line = line;
    }

    /// The line where the token is.
    pub const fn get_line(&self) -> i64 {
        self.line
    }

    /// Set the column where the token is.
    pub const fn set_row(&mut self, row: i64) {
        self.row = row;
    }

    /// The column where the token is.
    pub const fn get_row(&self) -> i64 {
        self.row
    }
}

/// `TOKEN(type, 'data', line, row)`; a [`GenericToken`] shows the name of its
/// type.
impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TOKEN(")?;
        if self.generic {
            write!(f, "{}", GenericToken::get_type_name(self.r#type))?;
        } else {
            write!(f, "{}", self.r#type)?;
        }
        let data = self.data.to_string_lossy();
        let data = data.trim_matches([' ', '\n', '\r', '\t', '\u{b}', '\0']);
        write!(f, ", '{data}', {}, {})", self.line, self.row)
    }
}
