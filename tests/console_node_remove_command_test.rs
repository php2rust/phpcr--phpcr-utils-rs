//! Port of tests/PHPCR/Tests/Util/Console/Command/NodeRemoveCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/NodeRemoveCommandTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::exception::is_a;
use php2rs_phpcr_phpcr_utils::console::command::NodeRemoveCommand;

use crate::console_support::{Mocks, execute_command, execute_command_error, permit_save};

#[test]
fn testRemove() {
    let mut mocks = Mocks::default();
    mocks
        .session
        .expect_remove_item()
        .times(1)
        .withf(|path| path == "/cms")
        .returning(|_| Ok(()));
    permit_save(&mut mocks.session);
    let mut application = mocks.application(NodeRemoveCommand::command());
    execute_command(
        &mut application,
        "phpcr:node:remove",
        &[
            ("--force", Value::Bool(true)),
            ("path", Value::from("/cms")),
        ],
        0,
    );
}

#[test]
fn testRemoveRoot() {
    let mut application = Mocks::default().application(NodeRemoveCommand::command());
    let error = execute_command_error(
        &mut application,
        "phpcr:node:remove",
        &[("--force", Value::Bool(true)), ("path", Value::from("/"))],
    );
    assert!(is_a(error.class(), "LogicException"), "{error:?}");
}
