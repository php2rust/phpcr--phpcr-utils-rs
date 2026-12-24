//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/Context/DefaultScannerContext.php

use std::ops::{Deref, DerefMut};

use super::ScannerContext;

/// A context for texts in the style of C: spaces and tabs, both kinds of
/// quotes, both kinds of comments, and the usual symbols.
#[derive(Debug, Clone)]
pub struct DefaultScannerContext(ScannerContext);

const SYMBOLS: &str = "<>+*%&/()=?#|!~[]{}$,;:.-_\\";

impl DefaultScannerContext {
    /// The context.
    pub fn new() -> Self {
        let mut context = ScannerContext::default();
        context.add_whitespace(" ");
        context.add_whitespace("\t");
        context.add_string_delimiter("'");
        context.add_string_delimiter("\"");
        context.add_line_comment_delimiter("//");
        context.add_block_comment_delimiter("/*", "*/");
        for symbol in SYMBOLS.chars() {
            context.add_symbol(symbol.encode_utf8(&mut [0; 4]));
        }
        Self(context)
    }
}

impl Default for DefaultScannerContext {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for DefaultScannerContext {
    type Target = ScannerContext;

    fn deref(&self) -> &ScannerContext {
        &self.0
    }
}

impl DerefMut for DefaultScannerContext {
    fn deref_mut(&mut self) -> &mut ScannerContext {
        &mut self.0
    }
}

impl From<DefaultScannerContext> for ScannerContext {
    fn from(context: DefaultScannerContext) -> Self {
        context.0
    }
}
