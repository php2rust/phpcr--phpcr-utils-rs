//! Port of tests/PHPCR/Tests/Util/Console/Command/NodeMoveCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/NodeMoveCommandTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr_utils::console::command::NodeMoveCommand;

use crate::console_support::{Mocks, execute_command};

#[test]
fn testCommand() {
    let mut mocks = Mocks::default();
    mocks
        .session
        .expect_move()
        .times(1)
        .withf(|source, destination| (source, destination) == ("/foo", "/bar"))
        .returning(|_, _| Ok(()));
    mocks.session.expect_save().times(1).returning(|| Ok(()));
    let mut application = mocks.application(NodeMoveCommand::command());
    execute_command(
        &mut application,
        "phpcr:node:move",
        &[
            ("source", Value::from("/foo")),
            ("destination", Value::from("/bar")),
        ],
        0,
    );
}
