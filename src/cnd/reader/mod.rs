//! What the scanner reads from.
//!
//! Upstream: none

mod buffer_reader;
mod file_reader;
mod reader_interface;

pub use buffer_reader::BufferReader;
pub use file_reader::FileReader;
pub use reader_interface::ReaderInterface;
