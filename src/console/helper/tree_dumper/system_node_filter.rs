//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Helper/TreeDumper/SystemNodeFilter.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ItemInterface;

use crate::{NodeHelper, TreeWalkerFilterInterface};

/// Does not visit the system nodes and properties.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemNodeFilter;

impl TreeWalkerFilterInterface for SystemNodeFilter {
    fn must_visit(&self, item: &dyn ItemInterface) -> Result<bool, Thrown> {
        Ok(!NodeHelper::is_system_item(item)?)
    }
}
