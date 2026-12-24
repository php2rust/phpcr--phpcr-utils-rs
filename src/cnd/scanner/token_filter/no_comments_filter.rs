//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/TokenFilter/NoCommentsFilter.php

use super::{TokenFilterInterface, TokenTypeFilter};
use crate::cnd::scanner::{GenericToken, Token};

/// Removes comments.
#[derive(Debug, Clone, Copy)]
pub struct NoCommentsFilter(TokenTypeFilter);

impl NoCommentsFilter {
    /// The filter.
    pub const fn new() -> Self {
        Self(TokenTypeFilter::new(GenericToken::TK_COMMENT))
    }
}

impl Default for NoCommentsFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl TokenFilterInterface for NoCommentsFilter {
    fn filter(&self, token: Token) -> Option<Token> {
        self.0.filter(token)
    }
}
