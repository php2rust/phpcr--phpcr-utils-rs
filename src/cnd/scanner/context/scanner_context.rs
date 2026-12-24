//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/Context/ScannerContext.php

use std::sync::Arc;

use crate::cnd::scanner::token_filter::TokenFilterInterface;

/// The white space, delimiters and symbols that a scanner looks for, and the
/// filters for the tokens that it finds. White space, string delimiters and
/// symbols are one byte.
#[derive(Debug, Clone, Default)]
pub struct ScannerContext {
    whitespaces: Vec<String>,
    string_delimiters: Vec<String>,
    line_comment_delimiters: Vec<String>,
    block_comment_delimiters: Vec<(String, String)>,
    symbols: Vec<String>,
    token_filters: Vec<Arc<dyn TokenFilterInterface>>,
}

impl ScannerContext {
    /// A second call with the same `start` replaces its end.
    pub fn add_block_comment_delimiter(&mut self, start: &str, end: &str) {
        match self
            .block_comment_delimiters
            .iter_mut()
            .find(|(known, _)| known == start)
        {
            Some(entry) => end.clone_into(&mut entry.1),
            None => self
                .block_comment_delimiters
                .push((start.to_owned(), end.to_owned())),
        }
    }

    /// The start and the end of each kind of block comment.
    pub fn get_block_comment_delimiters(&self) -> &[(String, String)] {
        &self.block_comment_delimiters
    }

    /// Add a start of a line comment.
    pub fn add_line_comment_delimiter(&mut self, delimiter: &str) {
        self.line_comment_delimiters.push(delimiter.to_owned());
    }

    /// The texts that start a line comment.
    pub fn get_line_comment_delimiters(&self) -> &[String] {
        &self.line_comment_delimiters
    }

    /// Add a character around a string.
    pub fn add_string_delimiter(&mut self, delimiter: &str) {
        add_once(&mut self.string_delimiters, delimiter);
    }

    /// The characters around a string.
    pub fn get_string_delimiters(&self) -> &[String] {
        &self.string_delimiters
    }

    /// Add a symbol.
    pub fn add_symbol(&mut self, symbol: &str) {
        add_once(&mut self.symbols, symbol);
    }

    /// The symbols.
    pub fn get_symbols(&self) -> &[String] {
        &self.symbols
    }

    /// Add a white space character.
    pub fn add_whitespace(&mut self, whitespace: &str) {
        add_once(&mut self.whitespaces, whitespace);
    }

    /// The white space characters.
    pub fn get_whitespaces(&self) -> &[String] {
        &self.whitespaces
    }

    /// Add a filter for the tokens.
    pub fn add_token_filter(&mut self, filter: Arc<dyn TokenFilterInterface>) {
        self.token_filters.push(filter);
    }

    /// The filters for the tokens.
    pub fn get_token_filters(&self) -> &[Arc<dyn TokenFilterInterface>] {
        &self.token_filters
    }
}

fn add_once(texts: &mut Vec<String>, text: &str) {
    if !texts.iter().any(|known| known == text) {
        texts.push(text.to_owned());
    }
}
