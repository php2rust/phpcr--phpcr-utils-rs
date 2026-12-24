//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/NotSupportedOperandException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::exception::register;

/// The query language does not have this operand.
#[derive(Debug)]
pub struct NotSupportedOperandException;

impl ExceptionClass for NotSupportedOperandException {
    const CLASS: &str = "PHPCR\\Util\\QOM\\NotSupportedOperandException";
    const PARENT: &str = "RuntimeException";
}

impl NotSupportedOperandException {
    /// The exception with a message that names the class of the operand.
    pub fn from_operand(class: &str) -> Thrown {
        Self::with_message(&format!("{class} is not supported by this query language"))
    }

    pub(super) fn with_message(message: &str) -> Thrown {
        register(Self::CLASS, Self::PARENT);
        Self::thrown(message)
    }
}
