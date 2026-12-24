//! Port of tests/PHPCR/Tests/Util/Console/Command/NodeDumpCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/NodeDumpCommandTest.php

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::mocks::MockNode;
use php2rs_phpcr_phpcr::{
    ExceptionClass, Item, ItemNotFoundException, ItemVisitorInterface, named_items,
};
use php2rs_phpcr_phpcr_utils::console::command::NodeDumpCommand;
use php2rs_phpcr_phpcr_utils::console::helper::{
    DumperOptions, PhpcrConsoleDumperHelper, PhpcrConsoleDumperHelperOverrides,
};
use php2rs_phpcr_phpcr_utils::{TreeWalker, TreeWalkerVisitor, UUIDHelper};
use symfony_console::output::output::OutputInterface;

use crate::console_support::{Mocks, execute_command, execute_command_error};

/// A visitor that does nothing.
#[derive(Debug)]
struct Nothing;

impl ItemVisitorInterface for Nothing {
    fn visit(&mut self, _item: &Item) -> Result<(), Thrown> {
        Ok(())
    }
}

impl TreeWalkerVisitor for Nothing {}

/// The mock of the helper: it counts the calls of `getTreeWalker()`, and
/// gives a walker that writes nothing.
struct Helper(Arc<AtomicUsize>);

impl PhpcrConsoleDumperHelperOverrides for Helper {
    fn get_tree_walker<'o>(
        &self,
        _helper: &PhpcrConsoleDumperHelper,
        _output: &'o mut (dyn OutputInterface + 'o),
        _options: &DumperOptions,
    ) -> TreeWalker<'o> {
        self.0.fetch_add(1, Ordering::Relaxed);
        TreeWalker::new(Box::new(Nothing), None)
    }
}

/// The node, which the walker must visit once: the `traverse()` that the
/// mock of upstream expects.
fn walked_node() -> Arc<MockNode> {
    let mut node = MockNode::new();
    node.expect_accept().times(1).returning(|_| Ok(()));
    node.expect_get_nodes()
        .times(1)
        .returning(|_, _| Ok(named_items(Vec::new())));
    Arc::new(node)
}

fn dump(mut mocks: Mocks, input: &[(&str, Value)]) {
    let calls = Arc::new(AtomicUsize::new(0));
    mocks.dumper_helper = PhpcrConsoleDumperHelper::with_overrides(Helper(Arc::clone(&calls)));
    let mut application = mocks.application(NodeDumpCommand::command());
    execute_command(&mut application, "phpcr:node:dump", input, 0);
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}

#[test]
fn testCommand() {
    let mut mocks = Mocks::default();
    let node = walked_node();
    mocks
        .session
        .expect_get_node()
        .times(1)
        .withf(|path, _| path == "/")
        .returning(move |_, _| Ok(Arc::clone(&node) as _));
    dump(mocks, &[]);
}

#[test]
fn testCommandIdentifier() {
    let uuid = UUIDHelper::generate_uuid();
    let mut mocks = Mocks::default();
    let node = walked_node();
    let expected = uuid.clone();
    mocks
        .session
        .expect_get_node_by_identifier()
        .times(1)
        .withf(move |id| id == expected)
        .returning(move |_| Ok(Arc::clone(&node) as _));
    dump(mocks, &[("identifier", Value::from(uuid.as_str()))]);
}

#[test]
fn testInvalidRefFormat() {
    let mut application = Mocks::default().application(NodeDumpCommand::command());
    let error = execute_command_error(
        &mut application,
        "phpcr:node:dump",
        &[("--ref-format", Value::from("xy"))],
    );
    assert_eq!(error.class(), "Exception");
}

#[test]
fn testNotFound() {
    let mut mocks = Mocks::default();
    mocks
        .session
        .expect_get_node()
        .times(1)
        .withf(|path, _| path == "/")
        .returning(|_, _| Err(ItemNotFoundException::thrown("")));
    let mut application = mocks.application(NodeDumpCommand::command());
    let display = execute_command(&mut application, "phpcr:node:dump", &[], 1);
    assert!(display.contains("does not exist"), "{display}");
}
