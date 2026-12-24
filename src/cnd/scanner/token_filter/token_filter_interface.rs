//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/TokenFilter/TokenFilterInterface.php

use std::fmt;

use crate::cnd::scanner::Token;

/// Looks at each token that a scanner finds.
pub trait TokenFilterInterface: fmt::Debug + Send + Sync {
    /// The token, or another one in its place; `None` removes it.
    fn filter(&self, token: Token) -> Option<Token>;
}
