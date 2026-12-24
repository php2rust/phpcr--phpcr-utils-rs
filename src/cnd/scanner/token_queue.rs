//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/TokenQueue.php

use std::slice::Iter;
use std::vec::IntoIter;

use super::Token;

/// A list of tokens and the position in it.
#[derive(Debug, Clone, Default)]
pub struct TokenQueue {
    tokens: Vec<Token>,
    position: usize,
}

impl TokenQueue {
    /// A queue at its first token.
    pub const fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    /// Add a token at the end.
    pub fn add(&mut self, token: Token) {
        self.tokens.push(token);
    }

    /// Go to the first token, and give it.
    pub fn reset(&mut self) -> Option<&Token> {
        self.position = 0;
        self.tokens.first()
    }

    /// Whether the position is after the last token.
    pub const fn is_eof(&self) -> bool {
        self.position >= self.tokens.len()
    }

    /// The token at `offset` from the position, without a move.
    ///
    /// After the last token, an `offset` other than 0 counts from the first
    /// token, as in PHP.
    pub fn peek(&self, offset: usize) -> Option<&Token> {
        if offset != 0 && self.is_eof() {
            return self.tokens.get(offset);
        }
        self.tokens.get(self.position + offset)
    }

    /// Take `count` tokens, and give the last one.
    pub fn get(&mut self, count: usize) -> Option<Token> {
        let mut token = None;
        for _ in 0..count {
            token = self.peek(0).cloned();
            self.next();
        }
        token
    }

    /// Go to the next token, and give it.
    #[expect(
        clippy::should_implement_trait,
        reason = "next() of upstream, which moves and gives the token after the move"
    )]
    pub fn next(&mut self) -> Option<&Token> {
        if !self.is_eof() {
            self.position += 1;
        }
        self.tokens.get(self.position)
    }

    /// All tokens, also those before the position.
    pub fn iter(&self) -> Iter<'_, Token> {
        self.tokens.iter()
    }
}

impl<'a> IntoIterator for &'a TokenQueue {
    type Item = &'a Token;
    type IntoIter = Iter<'a, Token>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl IntoIterator for TokenQueue {
    type Item = Token;
    type IntoIter = IntoIter<Token>;

    fn into_iter(self) -> Self::IntoIter {
        self.tokens.into_iter()
    }
}
