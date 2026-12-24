//! Port of tests/PHPCR/Tests/Util/Console/Command/WorkspaceImportCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/WorkspaceImportCommandTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::import_uuid_behavior_interface::{
    IMPORT_UUID_COLLISION_THROW, IMPORT_UUID_CREATE_NEW,
};
use php2rs_phpcr_phpcr::repository_interface::OPTION_XML_IMPORT_SUPPORTED;
use php2rs_phpcr_phpcr_utils::console::command::WorkspaceImportCommand;

use crate::console_support::{Mocks, ONCE, execute_command, permit_save};

fn import(behavior: i64, input: &[(&str, Value)]) {
    let mut mocks = Mocks {
        get_repository: ONCE,
        ..Mocks::default()
    };
    mocks.supports(OPTION_XML_IMPORT_SUPPORTED, ONCE);
    mocks
        .session
        .expect_import_xml()
        .times(1)
        .withf(move |parent, uri, uuid_behavior| {
            (parent, uri, *uuid_behavior) == ("/", "test_import.xml", behavior)
        })
        .returning(|_, _, _| Ok(()));
    permit_save(&mut mocks.session);
    let mut application = mocks.application(WorkspaceImportCommand::command());
    let display = execute_command(&mut application, "phpcr:workspace:import", input, 0);
    assert!(display.contains("Successfully imported"), "{display}");
}

#[test]
fn testImport() {
    import(
        IMPORT_UUID_CREATE_NEW,
        &[("filename", Value::from("test_import.xml"))],
    );
}

#[test]
fn testImportUuidBehaviorThrow() {
    import(
        IMPORT_UUID_COLLISION_THROW,
        &[
            ("filename", Value::from("test_import.xml")),
            ("--uuid-behavior", Value::from("throw")),
        ],
    );
}
