//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Reader/ReaderInterface.php

use std::fmt;

/// A text with a start position and a forward position: the text between the
/// two is what the scanner looks at. The positions are in bytes.
pub trait ReaderInterface: fmt::Debug {
    /// The byte that marks the end of the text.
    fn get_eof_marker(&self) -> u8;

    /// The byte at the forward position, without a move; `None` after the
    /// end marker.
    fn current_char(&self) -> Option<u8>;

    /// Whether the forward position is at the end.
    fn is_eof(&self) -> bool;

    /// The line of the start position, from 1.
    fn get_current_line(&self) -> i64;

    /// The column of the start position, from 1.
    fn get_current_column(&self) -> i64;

    /// The text between the start and the forward position.
    fn current(&self) -> &[u8];

    /// Move the forward position to the next byte, and give the current
    /// text.
    fn forward(&mut self) -> &[u8];

    /// Move the forward position to the next byte, and give the byte there.
    fn forward_char(&mut self) -> Option<u8>;

    /// Move the forward position back to the start position.
    fn rewind(&mut self);

    /// Give the current text, and move the start position after it.
    fn consume(&mut self) -> Vec<u8>;
}
