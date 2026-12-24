//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Reader/FileReader.php

use std::fs;

use php2rs_compatibility_tools::value::Thrown;

use super::{BufferReader, ReaderInterface};

/// Reads a file.
#[derive(Debug, Clone)]
pub struct FileReader {
    path: String,
    reader: BufferReader,
}

impl FileReader {
    /// A reader for the file at `path`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when there is no such file, or when it
    /// cannot be read.
    pub fn new(path: &str) -> Result<Self, Thrown> {
        let text = fs::read(path).map_err(|_| {
            Thrown::new(
                "InvalidArgumentException",
                format!("Invalid file '{path}'"),
                0,
            )
        })?;
        Ok(Self {
            path: path.to_owned(),
            reader: BufferReader::new(text),
        })
    }

    /// The path of the file.
    pub fn get_path(&self) -> &str {
        &self.path
    }
}

impl ReaderInterface for FileReader {
    fn get_eof_marker(&self) -> u8 {
        self.reader.get_eof_marker()
    }

    fn current_char(&self) -> Option<u8> {
        self.reader.current_char()
    }

    fn is_eof(&self) -> bool {
        self.reader.is_eof()
    }

    fn get_current_line(&self) -> i64 {
        self.reader.get_current_line()
    }

    fn get_current_column(&self) -> i64 {
        self.reader.get_current_column()
    }

    fn current(&self) -> &[u8] {
        self.reader.current()
    }

    fn forward(&mut self) -> &[u8] {
        self.reader.forward()
    }

    fn forward_char(&mut self) -> Option<u8> {
        self.reader.forward_char()
    }

    fn rewind(&mut self) {
        self.reader.rewind();
    }

    fn consume(&mut self) -> Vec<u8> {
        self.reader.consume()
    }
}
