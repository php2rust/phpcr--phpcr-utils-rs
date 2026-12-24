//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/TreeWalkerFilterInterface.php

use std::fmt;

use php_value::Thrown;
use php2rust_phpcr::ItemInterface;

/// Decides which items a [`TreeWalker`](crate::TreeWalker) visits.
pub trait TreeWalkerFilterInterface: fmt::Debug {
    /// Whether to visit the item.
    ///
    /// # Errors
    ///
    /// The errors of the item.
    fn must_visit(&self, item: &dyn ItemInterface) -> Result<bool, Thrown>;
}
