//! Port of tests/PHPCR/Tests/Util/Console/Command/WorkspaceCreateCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/WorkspaceCreateCommandTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::repository_interface::OPTION_WORKSPACE_MANAGEMENT_SUPPORTED;
use php2rs_phpcr_phpcr_utils::console::command::WorkspaceCreateCommand;

use crate::console_support::{Mocks, ONCE, execute_command};
use crate::support::strings;

#[test]
fn testCreate() {
    let mut mocks = Mocks {
        get_workspace: ONCE,
        get_repository: ONCE,
        ..Mocks::default()
    };
    mocks.supports(OPTION_WORKSPACE_MANAGEMENT_SUPPORTED, ONCE);
    mocks
        .workspace
        .expect_create_workspace()
        .times(1)
        .withf(|name, _| name == "test_workspace")
        .returning(|_, _| Ok(()));
    mocks
        .workspace
        .expect_get_accessible_workspace_names()
        .times(1)
        .returning(|| Ok(strings(&["default"])));
    let mut application = mocks.application(WorkspaceCreateCommand::command());
    execute_command(
        &mut application,
        "phpcr:workspace:create",
        &[("name", Value::from("test_workspace"))],
        0,
    );
}

/// The handling of `--ignore-existing`.
#[test]
fn testCreateExisting() {
    let mut mocks = Mocks {
        get_workspace: 2..=2,
        get_repository: 2..=2,
        ..Mocks::default()
    };
    mocks.supports(OPTION_WORKSPACE_MANAGEMENT_SUPPORTED, 2..=2);
    mocks
        .workspace
        .expect_get_accessible_workspace_names()
        .times(2)
        .returning(|| Ok(strings(&["default", "test"])));
    let mut application = mocks.application(WorkspaceCreateCommand::command());

    let display = execute_command(
        &mut application,
        "phpcr:workspace:create",
        &[("name", Value::from("test"))],
        2,
    );
    assert!(
        display.contains("already has a workspace called \"test\""),
        "{display}"
    );

    let display = execute_command(
        &mut application,
        "phpcr:workspace:create",
        &[
            ("name", Value::from("test")),
            ("--ignore-existing", Value::Bool(true)),
        ],
        0,
    );
    assert!(
        display.contains("already has a workspace called \"test\""),
        "{display}"
    );
}
