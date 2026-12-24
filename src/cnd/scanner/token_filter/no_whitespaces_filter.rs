//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/TokenFilter/NoWhitespacesFilter.php

use super::{TokenFilterInterface, TokenTypeFilter};
use crate::cnd::scanner::{GenericToken, Token};

/// Removes white space.
#[derive(Debug, Clone, Copy)]
pub struct NoWhitespacesFilter(TokenTypeFilter);

impl NoWhitespacesFilter {
    /// The filter.
    pub const fn new() -> Self {
        Self(TokenTypeFilter::new(GenericToken::TK_WHITESPACE))
    }
}

impl Default for NoWhitespacesFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenFilterInterface for NoWhitespacesFilter {
    fn filter(&self, token: Token) -> Option<Token> {
        self.0.filter(token)
    }
}
