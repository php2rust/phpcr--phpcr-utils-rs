//! Port of tests/PHPCR/Tests/Util/Console/Command/WorkspaceListCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/WorkspaceListCommandTest.php

use php2rs_phpcr_phpcr_utils::console::command::WorkspaceListCommand;

use crate::console_support::{Mocks, ONCE, execute_command};
use crate::support::strings;

#[test]
fn testNodeTypeList() {
    let mut mocks = Mocks {
        get_workspace: ONCE,
        ..Mocks::default()
    };
    mocks
        .workspace
        .expect_get_accessible_workspace_names()
        .times(1)
        .returning(|| Ok(strings(&["foo", "bar"])));
    let mut application = mocks.application(WorkspaceListCommand::command());
    let display = execute_command(&mut application, "phpcr:workspace:list", &[], 0);
    assert_eq!(
        display,
        "The following 2 workspaces are available:\nfoo\nbar\n"
    );
}
