//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/TokenFilter/TokenFilterChain.php

use std::sync::Arc;

use super::TokenFilterInterface;
use crate::cnd::scanner::Token;

/// Several filters, one after the other.
#[derive(Debug, Clone, Default)]
pub struct TokenFilterChain {
    filters: Vec<Arc<dyn TokenFilterInterface>>,
}

impl TokenFilterChain {
    /// Add a filter at the end.
    pub fn add_filter(&mut self, filter: Arc<dyn TokenFilterInterface>) {
        self.filters.push(filter);
    }
}

impl TokenFilterInterface for TokenFilterChain {
    fn filter(&self, token: Token) -> Option<Token> {
        self.filters
            .iter()
            .try_fold(token, |token, filter| filter.filter(token))
    }
}
