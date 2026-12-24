//! Port of tests/PHPCR/Tests/Util/Console/Command/NodeTypeListCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/NodeTypeListCommandTest.php

use std::sync::Arc;

use php2rs_phpcr_phpcr::mocks::MockNodeTypeManager;
use php2rs_phpcr_phpcr::named_items;
use php2rs_phpcr_phpcr_utils::console::command::NodeTypeListCommand;

use crate::console_support::{Mocks, ONCE, execute_command};

#[test]
fn testNodeTypeList() {
    let mut node_type_manager = MockNodeTypeManager::new();
    node_type_manager
        .expect_get_all_node_types()
        .times(1)
        .returning(|| Ok(named_items(Vec::new())));
    let node_type_manager = Arc::new(node_type_manager);

    let mut mocks = Mocks {
        get_workspace: ONCE,
        ..Mocks::default()
    };
    mocks
        .workspace
        .expect_get_node_type_manager()
        .times(1)
        .returning(move || Ok(Arc::clone(&node_type_manager) as _));
    let mut application = mocks.application(NodeTypeListCommand::command());
    execute_command(&mut application, "phpcr:node-type:list", &[], 0);
}
