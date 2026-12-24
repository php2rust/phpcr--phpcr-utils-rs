//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Exception/ScannerException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::exception::register;

use crate::cnd::reader::ReaderInterface;

/// The CND text cannot be divided into tokens.
#[derive(Debug)]
pub struct ScannerException;

impl ExceptionClass for ScannerException {
    const CLASS: &str = "PHPCR\\Util\\CND\\Exception\\ScannerException";
    const PARENT: &str = "Exception";
}

impl ScannerException {
    /// `new ScannerException($reader, $msg)`: the message has the position
    /// and the current text, which this takes from the reader.
    pub fn at_position(reader: &mut dyn ReaderInterface, message: &str) -> Thrown {
        register(Self::CLASS, Self::PARENT);
        let mut text = format!(
            "SCANNER ERROR: {message} at line {}, column {}.\nCurrent buffer \"",
            reader.get_current_line(),
            reader.get_current_column()
        )
        .into_bytes();
        text.extend(reader.consume());
        text.push(b'"');
        Self::thrown(text)
    }
}
