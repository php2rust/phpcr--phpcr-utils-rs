//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/TokenFilter/TokenTypeFilter.php

use super::TokenFilterInterface;
use crate::cnd::scanner::Token;

/// Removes the tokens of one type.
#[derive(Debug, Clone, Copy)]
pub struct TokenTypeFilter {
    r#type: i64,
}

impl TokenTypeFilter {
    /// A filter that removes the tokens of a type.
    pub const fn new(token_type: i64) -> Self {
        Self { r#type: token_type }
    }
}

impl TokenFilterInterface for TokenTypeFilter {
    fn filter(&self, token: Token) -> Option<Token> {
        (token.get_type() != self.r#type).then_some(token)
    }
}
