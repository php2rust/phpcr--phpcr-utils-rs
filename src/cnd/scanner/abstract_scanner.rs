//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/AbstractScanner.php

use std::mem;

use super::context::ScannerContext;
use super::{Token, TokenQueue};
use crate::cnd::reader::ReaderInterface;

/// What scanners have in common: the context, and the queue of the tokens
/// that they found.
#[derive(Debug)]
pub struct AbstractScanner {
    queue: TokenQueue,
    context: ScannerContext,
}

impl AbstractScanner {
    /// A scanner with an empty queue.
    pub fn new(context: ScannerContext) -> Self {
        Self {
            queue: TokenQueue::default(),
            context,
        }
    }

    /// The delimiters, symbols and filters.
    pub const fn context(&self) -> &ScannerContext {
        &self.context
    }

    /// Start with an empty queue.
    pub fn reset_queue(&mut self) {
        self.queue = TokenQueue::default();
    }

    /// The token after all filters; `None` when a filter removes it.
    pub fn apply_filters(&self, token: Token) -> Option<Token> {
        self.context
            .get_token_filters()
            .iter()
            .try_fold(token, |token, filter| filter.filter(token))
    }

    /// The queue; the scanner continues with an empty one.
    pub fn take_queue(&mut self) -> TokenQueue {
        mem::take(&mut self.queue)
    }

    /// Give the token the position of the reader, and add it to the queue
    /// when no filter removes it.
    pub fn add_token(&mut self, reader: &dyn ReaderInterface, mut token: Token) {
        token.set_line(reader.get_current_line());
        token.set_row(reader.get_current_column());
        if let Some(token) = self.apply_filters(token) {
            self.queue.add(token);
        }
    }
}
