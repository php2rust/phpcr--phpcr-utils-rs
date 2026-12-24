//! Port of tests/PHPCR/Tests/Util/Console/Command/WorkspaceExportCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/WorkspaceExportCommandTest.php

use std::fs;
use std::path::Path;

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::repository_interface::OPTION_XML_EXPORT_SUPPORTED;
use php2rs_phpcr_phpcr_utils::console::command::WorkspaceExportCommand;

use crate::console_support::{Mocks, ONCE, execute_command};

/// Upstream writes the file `test` to the working directory. This test
/// writes it to the directory that Cargo has for the files of tests.
#[test]
fn testNodeTypeList() {
    let mut mocks = Mocks {
        get_repository: ONCE,
        ..Mocks::default()
    };
    mocks.supports(OPTION_XML_EXPORT_SUPPORTED, ONCE);
    mocks
        .session
        .expect_export_system_view()
        .times(1)
        .returning(|_, _, _, _| Ok(()));

    let file = concat!(env!("CARGO_TARGET_TMPDIR"), "/phpcr-utils-export-test");
    assert!(
        !Path::new(file).exists(),
        "test export file must not exist, it will be overwritten"
    );
    let mut application = mocks.application(WorkspaceExportCommand::command());
    execute_command(
        &mut application,
        "phpcr:workspace:export",
        &[("filename", Value::from(file))],
        0,
    );
    fs::remove_file(file).unwrap();
}
