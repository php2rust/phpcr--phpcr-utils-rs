//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Scanner/GenericScanner.php

use php2rs_compatibility_tools::value::Thrown;

use super::context::ScannerContext;
use super::{AbstractScanner, GenericToken, TokenQueue};
use crate::cnd::exception::ScannerException;
use crate::cnd::reader::ReaderInterface;

/// A scanner for texts of many kinds: white space, newlines, strings,
/// comments, identifiers and symbols. The context has the delimiters and the
/// symbols.
#[derive(Debug)]
pub struct GenericScanner {
    scanner: AbstractScanner,
}

impl GenericScanner {
    /// A scanner that follows `context`.
    pub fn new(context: impl Into<ScannerContext>) -> Self {
        Self {
            scanner: AbstractScanner::new(context.into()),
        }
    }

    /// The tokens of the text of `reader`.
    ///
    /// # Errors
    ///
    /// `ScannerException` for a string or a block comment without an end.
    /// Upstream never stops for a string without an end in the last line;
    /// this is an error here too.
    pub fn scan(&mut self, reader: &mut dyn ReaderInterface) -> Result<TokenQueue, Thrown> {
        self.scanner.reset_queue();
        while !reader.is_eof() {
            let found = self.consume_comments(reader)?
                || self.consume_new_line(reader)
                || self.consume_spaces(reader)
                || self.consume_string(reader)?
                || self.consume_identifiers(reader)
                || self.consume_symbols(reader);
            if !found {
                // Upstream reports the byte after the unknown one.
                let next = reader.forward_char();
                reader.consume();
                if next != Some(reader.get_eof_marker()) {
                    let data: Vec<u8> = next.into_iter().collect();
                    self.add(reader, GenericToken::TK_UNKNOWN, data);
                }
            }
        }
        Ok(self.scanner.take_queue())
    }

    fn add(&mut self, reader: &dyn ReaderInterface, r#type: i64, data: Vec<u8>) {
        self.scanner
            .add_token(reader, GenericToken::new(r#type, data));
    }

    fn is_whitespace(&self, byte: Option<u8>) -> bool {
        contains(self.scanner.context().get_whitespaces(), byte)
    }

    fn consume_spaces(&mut self, reader: &mut dyn ReaderInterface) -> bool {
        if !self.is_whitespace(reader.current_char()) {
            return false;
        }
        while self.is_whitespace(reader.forward_char()) {}
        let data = reader.consume();
        self.add(reader, GenericToken::TK_WHITESPACE, data);
        true
    }

    fn consume_new_line(&mut self, reader: &mut dyn ReaderInterface) -> bool {
        if reader.current_char() != Some(b'\n') {
            return false;
        }
        self.add(reader, GenericToken::TK_NEWLINE, b"\n".to_vec());
        while reader.forward() == b"\n" {
            reader.consume();
            reader.forward();
        }
        reader.rewind();
        true
    }

    fn consume_string(&mut self, reader: &mut dyn ReaderInterface) -> Result<bool, Thrown> {
        let delimiter = reader.current_char();
        if !contains(self.scanner.context().get_string_delimiters(), delimiter) {
            return Ok(false);
        }
        let mut next = reader.forward_char();
        while next != delimiter {
            match next {
                Some(b'\n') => {
                    return Err(ScannerException::at_position(
                        reader,
                        "Newline detected in string",
                    ));
                }
                None => {
                    return Err(ScannerException::at_position(reader, "Unterminated string"));
                }
                Some(_) => next = reader.forward_char(),
            }
        }
        reader.forward();
        let data = reader.consume();
        self.add(reader, GenericToken::TK_STRING, data);
        Ok(true)
    }

    fn consume_comments(&mut self, reader: &mut dyn ReaderInterface) -> Result<bool, Thrown> {
        Ok(self.consume_block_comments(reader)? || self.consume_line_comments(reader))
    }

    fn consume_block_comments(&mut self, reader: &mut dyn ReaderInterface) -> Result<bool, Thrown> {
        let current = reader.current_char();
        let Some((start, end)) = self
            .scanner
            .context()
            .get_block_comment_delimiters()
            .iter()
            .find(|(start, _)| starts_with(start, current))
            .cloned()
        else {
            return Ok(false);
        };
        forward_by(reader, start.len());
        if reader.current() != start.as_bytes() {
            // Not a comment: look at these bytes again.
            reader.rewind();
            return Ok(false);
        }
        let mut next = reader.forward_char();
        while !reader.is_eof() {
            if starts_with(&end, next) {
                forward_by(reader, end.len());
                let text = reader.current();
                if text[text.len().saturating_sub(2)..] == *end.as_bytes() {
                    let data = reader.consume();
                    self.add(reader, GenericToken::TK_COMMENT, data);
                    return Ok(true);
                }
            }
            next = reader.forward_char();
        }
        Err(ScannerException::at_position(
            reader,
            "Unterminated block comment",
        ))
    }

    fn consume_line_comments(&mut self, reader: &mut dyn ReaderInterface) -> bool {
        let current = reader.current_char();
        let Some(delimiter) = self
            .scanner
            .context()
            .get_line_comment_delimiters()
            .iter()
            .find(|delimiter| starts_with(delimiter, current))
            .cloned()
        else {
            return false;
        };
        forward_by(reader, delimiter.len());
        if reader.current() != delimiter.as_bytes() {
            reader.rewind();
            return false;
        }
        let mut next = reader.current_char();
        while !reader.is_eof() && next != Some(b'\n') {
            next = reader.forward_char();
        }
        let data = reader.consume();
        self.add(reader, GenericToken::TK_COMMENT, data);
        true
    }

    fn consume_identifiers(&mut self, reader: &mut dyn ReaderInterface) -> bool {
        if !reader
            .current_char()
            .is_some_and(|byte| byte.is_ascii_alphabetic())
        {
            return false;
        }
        while reader
            .forward_char()
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {}
        let data = reader.consume();
        self.add(reader, GenericToken::TK_IDENTIFIER, data);
        true
    }

    fn consume_symbols(&mut self, reader: &mut dyn ReaderInterface) -> bool {
        let mut found = false;
        let mut next = reader.current_char();
        while let Some(byte) = next
            && contains(self.scanner.context().get_symbols(), next)
        {
            found = true;
            self.add(reader, GenericToken::TK_SYMBOL, vec![byte]);
            reader.consume();
            next = reader.forward_char();
        }
        reader.consume();
        found
    }
}

/// `in_array($byte, $texts, true)`.
fn contains(texts: &[String], byte: Option<u8>) -> bool {
    byte.is_some_and(|byte| texts.iter().any(|text| text.as_bytes() == [byte]))
}

fn starts_with(text: &str, byte: Option<u8>) -> bool {
    byte.is_some() && text.as_bytes().first().copied() == byte
}

fn forward_by(reader: &mut dyn ReaderInterface, count: usize) {
    for _ in 0..count {
        reader.forward();
    }
}
