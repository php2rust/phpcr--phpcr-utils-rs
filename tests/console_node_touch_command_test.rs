//! Port of tests/PHPCR/Tests/Util/Console/Command/NodeTouchCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/NodeTouchCommandTest.php

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::mocks::{MockNode, MockNodeType};
use php2rs_phpcr_phpcr::{ExceptionClass, NodeInterface, PathNotFoundException};
use php2rs_phpcr_phpcr_utils::console::command::NodeTouchCommand;
use php2rs_phpcr_phpcr_utils::console::helper::{
    NodeOperations, PhpcrHelper, PhpcrHelperOverrides,
};
use symfony_console::exception::Result;
use symfony_console::output::output::OutputInterface;

use crate::console_support::{Mocks, execute_command, list, permit_save};

type Calls = Arc<Mutex<Vec<(Arc<dyn NodeInterface>, NodeOperations)>>>;

/// The mock of the helper: it keeps the calls of `processNode()`, and does
/// nothing else.
#[derive(Default, Clone)]
struct Helper(Calls);

impl PhpcrHelperOverrides for Helper {
    fn process_node(
        &self,
        _helper: &PhpcrHelper,
        _output: &mut dyn OutputInterface,
        node: &Arc<dyn NodeInterface>,
        operations: &NodeOperations,
    ) -> Result<()> {
        self.0
            .lock()
            .unwrap()
            .push((Arc::clone(node), operations.clone()));
        Ok(())
    }
}

#[test]
fn testTouch() {
    let mut mocks = Mocks::default();
    let mut node = MockNode::new();
    node.expect_add_node()
        .times(1)
        .withf(|name, _| name == "cms")
        .returning(|_, _| Ok(Arc::new(MockNode::new())));
    let node = Arc::new(node);
    mocks
        .session
        .expect_get_node()
        .times(2)
        .returning(move |path, _| match path {
            "/" => Ok(Arc::clone(&node) as _),
            "/cms" => Err(PathNotFoundException::thrown("")),
            path => panic!("Unexpected {path}"),
        });
    mocks.session.expect_save().times(1).returning(|| Ok(()));

    let mut application = mocks.application_with(NodeTouchCommand::command(), |session| {
        PhpcrHelper::with_overrides(session, Helper::default())
    });
    execute_command(
        &mut application,
        "phpcr:node:touch",
        &[("path", Value::from("/cms"))],
        0,
    );
}

#[test]
fn testUpdate() {
    let mut node_type = MockNodeType::new();
    node_type
        .expect_get_name()
        .times(1)
        .returning(|| Some("nt:unstructured".to_owned()));
    let node_type = Arc::new(node_type);
    let mut node = MockNode::new();
    node.expect_get_primary_node_type()
        .times(1)
        .returning(move || Ok(Arc::clone(&node_type) as _));
    let node: Arc<dyn NodeInterface> = Arc::new(node);

    let mut mocks = Mocks::default();
    let found = Arc::clone(&node);
    mocks
        .session
        .expect_get_node()
        .times(1)
        .withf(|path, _| path == "/cms")
        .returning(move |_, _| Ok(Arc::clone(&found)));
    permit_save(&mut mocks.session);

    let helper = Helper::default();
    let calls = Arc::clone(&helper.0);
    let mut application = mocks.application_with(NodeTouchCommand::command(), |session| {
        PhpcrHelper::with_overrides(session, helper)
    });
    execute_command(
        &mut application,
        "phpcr:node:touch",
        &[
            ("path", Value::from("/cms")),
            ("--set-prop", list(&["foo=bar"])),
            ("--remove-prop", list(&["bar"])),
            ("--add-mixin", list(&["foo:bar"])),
            ("--remove-mixin", list(&["bar:foo"])),
            ("--dump", Value::Bool(true)),
        ],
        0,
    );

    let calls = calls.lock().unwrap();
    let [(actual, operations)] = &calls[..] else {
        panic!("one call of processNode() expected, got {}", calls.len());
    };
    assert!(Arc::ptr_eq(actual, &node));
    assert_eq!(operations.set_prop, ["foo=bar"]);
    assert_eq!(operations.remove_prop, ["bar"]);
    assert_eq!(operations.add_mixins, ["foo:bar"]);
    assert_eq!(operations.remove_mixins, ["bar:foo"]);
    assert_eq!(operations.apply_closures.len(), 0);
    assert!(operations.dump);
    drop(calls);
}
