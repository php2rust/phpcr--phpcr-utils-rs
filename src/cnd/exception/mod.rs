//! The errors of the CND classes.
//!
//! Upstream: none

mod parser_exception;
mod scanner_exception;

pub use parser_exception::ParserException;
pub use scanner_exception::ScannerException;
