//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/NotSupportedConstraintException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::exception::register;

/// The query language does not have this constraint.
#[derive(Debug)]
pub struct NotSupportedConstraintException;

impl ExceptionClass for NotSupportedConstraintException {
    const CLASS: &str = "PHPCR\\Util\\QOM\\NotSupportedConstraintException";
    const PARENT: &str = "RuntimeException";
}

impl NotSupportedConstraintException {
    /// The exception with a message that names the class of the constraint.
    pub fn from_constraint(class: &str) -> Thrown {
        Self::with_message(&format!("{class} is not supported by this query language"))
    }

    pub(super) fn with_message(message: &str) -> Thrown {
        register(Self::CLASS, Self::PARENT);
        Self::thrown(message)
    }
}
