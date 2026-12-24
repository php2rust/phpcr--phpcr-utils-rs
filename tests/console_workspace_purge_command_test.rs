//! Port of tests/PHPCR/Tests/Util/Console/Command/WorkspacePurgeCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/WorkspacePurgeCommandTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::mocks::MockNode;
use php2rs_phpcr_phpcr::named_items;
use php2rs_phpcr_phpcr_utils::console::command::WorkspacePurgeCommand;

use crate::console_support::{Mocks, execute_command, permit_save};

#[test]
fn testNodeTypePurge() {
    let mut node = MockNode::new();
    node.expect_get_properties()
        .times(1)
        .returning(|_| Ok(named_items(Vec::new())));
    node.expect_get_nodes()
        .times(1)
        .returning(|_, _| Ok(named_items(Vec::new())));
    let node = Arc::new(node);

    let mut mocks = Mocks::default();
    mocks
        .session
        .expect_get_root_node()
        .times(1)
        .returning(move || Ok(Arc::clone(&node) as _));
    permit_save(&mut mocks.session);
    let mut application = mocks.application(WorkspacePurgeCommand::command());
    execute_command(
        &mut application,
        "phpcr:workspace:purge",
        &[("--force", Value::Bool(true))],
        0,
    );
}
