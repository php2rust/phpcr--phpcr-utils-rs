//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/Context/DefaultScannerContextWithoutSpacesAndComments.php

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use super::{DefaultScannerContext, ScannerContext};
use crate::cnd::scanner::token_filter::{NoCommentsFilter, NoNewlinesFilter, NoWhitespacesFilter};

/// [`DefaultScannerContext`] with filters that remove newlines, white space
/// and comments.
#[derive(Debug, Clone)]
pub struct DefaultScannerContextWithoutSpacesAndComments(ScannerContext);

impl DefaultScannerContextWithoutSpacesAndComments {
    /// The context.
    pub fn new() -> Self {
        let mut context = ScannerContext::from(DefaultScannerContext::new());
        context.add_token_filter(Arc::new(NoNewlinesFilter::new()));
        context.add_token_filter(Arc::new(NoWhitespacesFilter::new()));
        context.add_token_filter(Arc::new(NoCommentsFilter::new()));
        Self(context)
    }
}

impl Default for DefaultScannerContextWithoutSpacesAndComments {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for DefaultScannerContextWithoutSpacesAndComments {
    type Target = ScannerContext;

    fn deref(&self) -> &ScannerContext {
        &self.0
    }
}

impl DerefMut for DefaultScannerContextWithoutSpacesAndComments {
    fn deref_mut(&mut self) -> &mut ScannerContext {
        &mut self.0
    }
}

impl From<DefaultScannerContextWithoutSpacesAndComments> for ScannerContext {
    fn from(context: DefaultScannerContextWithoutSpacesAndComments) -> Self {
        context.0
    }
}
