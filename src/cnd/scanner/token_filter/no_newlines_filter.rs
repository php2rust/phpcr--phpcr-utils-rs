//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/TokenFilter/NoNewlinesFilter.php

use super::{TokenFilterInterface, TokenTypeFilter};
use crate::cnd::scanner::{GenericToken, Token};

/// Removes newlines.
#[derive(Debug, Clone, Copy)]
pub struct NoNewlinesFilter(TokenTypeFilter);

impl NoNewlinesFilter {
    /// The filter.
    pub const fn new() -> Self {
        Self(TokenTypeFilter::new(GenericToken::TK_NEWLINE))
    }
}

impl Default for NoNewlinesFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenFilterInterface for NoNewlinesFilter {
    fn filter(&self, token: Token) -> Option<Token> {
        self.0.filter(token)
    }
}
