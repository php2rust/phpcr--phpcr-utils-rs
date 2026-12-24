//! Port of tests/PHPCR/Tests/Util/Console/Command/WorkspaceDeleteCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/WorkspaceDeleteCommandTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::repository_interface::OPTION_WORKSPACE_MANAGEMENT_SUPPORTED;
use php2rs_phpcr_phpcr_utils::console::command::WorkspaceDeleteCommand;

use crate::console_support::{Mocks, ONCE, execute_command};
use crate::support::strings;

fn delete(mocks: Mocks) -> String {
    let mut application = mocks.application(WorkspaceDeleteCommand::command());
    execute_command(
        &mut application,
        "phpcr:workspace:delete",
        &[
            ("name", Value::from("test_workspace")),
            ("--force", Value::from("true")),
        ],
        0,
    )
}

#[test]
fn testDelete() {
    let mut mocks = Mocks {
        get_workspace: ONCE,
        get_repository: ONCE,
        ..Mocks::default()
    };
    mocks
        .workspace
        .expect_get_accessible_workspace_names()
        .times(1)
        .returning(|| Ok(strings(&["default", "test_workspace", "other"])));
    mocks.supports(OPTION_WORKSPACE_MANAGEMENT_SUPPORTED, ONCE);
    mocks
        .workspace
        .expect_delete_workspace()
        .times(1)
        .withf(|name| name == "test_workspace")
        .returning(|_| Ok(()));
    let display = delete(mocks);
    assert!(
        display.contains("Deleted workspace 'test_workspace'."),
        "{display}"
    );
}

#[test]
fn testDeleteNonexistent() {
    let mut mocks = Mocks {
        get_workspace: ONCE,
        ..Mocks::default()
    };
    mocks
        .workspace
        .expect_get_accessible_workspace_names()
        .times(1)
        .returning(|| Ok(strings(&["default", "other"])));
    let display = delete(mocks);
    assert!(
        display.contains("Workspace 'test_workspace' does not exist."),
        "{display}"
    );
}
