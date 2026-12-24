//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Reader/BufferReader.php

use super::ReaderInterface;

const EOF_MARKER: u8 = 1;

/// Reads a string.
#[derive(Debug, Clone)]
pub struct BufferReader {
    buffer: Vec<u8>,
    start: usize,
    forward: usize,
    line: i64,
    column: i64,
    next_line: i64,
    next_column: i64,
}

impl BufferReader {
    /// A reader at the start of `buffer`, where `\r\n` becomes `\n`.
    pub fn new(buffer: impl AsRef<[u8]>) -> Self {
        let mut text = Vec::with_capacity(buffer.as_ref().len() + 1);
        for &byte in buffer.as_ref() {
            if byte == b'\n' && text.last() == Some(&b'\r') {
                text.pop();
            }
            text.push(byte);
        }
        text.push(EOF_MARKER);
        Self {
            buffer: text,
            start: 0,
            forward: 0,
            line: 1,
            column: 1,
            next_line: 1,
            next_column: 1,
        }
    }

    /// Go back to the start.
    pub const fn reset(&mut self) {
        self.start = 0;
        self.forward = 0;
        self.line = 1;
        self.column = 1;
        self.next_line = 1;
        self.next_column = 1;
    }

    /// The text that is read, with the end marker.
    pub fn buffer(&self) -> &[u8] {
        &self.buffer
    }

    /// The start position.
    pub const fn start_pos(&self) -> usize {
        self.start
    }

    /// The forward position.
    pub const fn forward_pos(&self) -> usize {
        self.forward
    }
}

impl ReaderInterface for BufferReader {
    fn get_eof_marker(&self) -> u8 {
        EOF_MARKER
    }

    fn current_char(&self) -> Option<u8> {
        self.buffer.get(self.forward).copied()
    }

    fn is_eof(&self) -> bool {
        self.current_char().is_none_or(|byte| byte == EOF_MARKER)
    }

    fn get_current_line(&self) -> i64 {
        self.line
    }

    fn get_current_column(&self) -> i64 {
        self.column
    }

    fn current(&self) -> &[u8] {
        &self.buffer[self.start..self.forward]
    }

    fn forward(&mut self) -> &[u8] {
        if self.forward < self.buffer.len() {
            self.forward += 1;
            self.next_column += 1;
        }
        if self.current() == b"\n" {
            self.next_line += 1;
            self.next_column = 1;
        }
        self.current()
    }

    fn forward_char(&mut self) -> Option<u8> {
        self.forward();
        self.current_char()
    }

    fn rewind(&mut self) {
        self.forward = self.start;
        self.next_line = self.line;
        self.next_column = self.column;
    }

    fn consume(&mut self) -> Vec<u8> {
        let current = self.current().to_vec();
        if current != [EOF_MARKER] {
            self.start = self.forward;
        }
        self.line = self.next_line;
        self.column = self.next_column;
        current
    }
}
