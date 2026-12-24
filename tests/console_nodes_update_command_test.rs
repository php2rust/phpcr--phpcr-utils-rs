//! Port of tests/PHPCR/Tests/Util/Console/Command/NodesUpdateCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/NodesUpdateCommandTest.php

use std::sync::Arc;

use mockall::Sequence;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_phpcr_phpcr::mocks::{MockNode, MockProperty, MockQuery};
use php2rs_phpcr_phpcr_utils::console::command::NodesUpdateCommand;
use php2rs_phpcr_phpcr_utils::console::helper::{NodeClosure, PhpcrHelper};

use crate::console_support::{
    Mocks, execute_command, execute_command_error, list, permit_save, query_result,
};

/// `setupQueryManager()`, and the node that the query finds.
fn setup_query_manager(mocks: &mut Mocks, statement: &'static str, node: MockNode) {
    let result = query_result(vec![node]);
    let mut query = MockQuery::new();
    query
        .expect_execute()
        .returning(move || Ok(Arc::clone(&result)));
    let query = Arc::new(query);
    mocks
        .query_manager
        .expect_create_query()
        .withf(move |query, language| (query, language) == (statement, "JCR-SQL2"))
        .returning(move |_, _| Ok(Arc::clone(&query) as _));
    permit_save(&mut mocks.session);
}

/// The options of `provideNodeUpdate()`.
#[derive(Default)]
struct Case {
    query: Option<&'static str>,
    set_prop: &'static [(&'static str, &'static str)],
    remove_prop: &'static [&'static str],
    add_mixin: &'static [&'static str],
    remove_mixin: &'static [&'static str],
    exception: Option<&'static str>,
}

#[test]
fn testNodeUpdate() {
    for case in [
        // No query specified
        Case {
            exception: Some("InvalidArgumentException"),
            ..Case::default()
        },
        // Specify query
        Case {
            query: Some("SELECT * FROM nt:unstructured WHERE foo=\"bar\""),
            ..Case::default()
        },
        // Set, remote properties and mixins
        Case {
            query: Some("SELECT * FROM nt:unstructured"),
            set_prop: &[("foo", "bar")],
            remove_prop: &["bar"],
            add_mixin: &["mixin1"],
            remove_mixin: &["mixin1"],
            exception: None,
        },
    ] {
        node_update(&case);
    }
}

fn node_update(case: &Case) {
    let mut node = MockNode::new();
    let mut sequence = Sequence::new();
    let set = case
        .set_prop
        .iter()
        .map(|(name, value)| (*name, Value::from(*value)));
    let removed = case.remove_prop.iter().map(|name| (*name, Value::Null));
    for (expected_name, expected) in set.chain(removed) {
        node.expect_set_property()
            .times(1)
            .in_sequence(&mut sequence)
            .withf(move |name, value, r#type| {
                name == expected_name && value.identical(&expected) && r#type.is_none()
            })
            .returning(|_, _, _| Ok(Arc::new(MockProperty::new())));
    }
    for mixin in case.add_mixin {
        node.expect_add_mixin()
            .times(1)
            .withf(move |name| name == *mixin)
            .returning(|_| Ok(()));
    }
    for mixin in case.remove_mixin {
        node.expect_remove_mixin()
            .times(1)
            .withf(move |name| name == *mixin)
            .returning(|_| Ok(()));
    }

    let mut mocks = Mocks::default();
    setup_query_manager(&mut mocks, case.query.unwrap_or_default(), node);
    let set: Vec<String> = case
        .set_prop
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    let set: Vec<&str> = set.iter().map(String::as_str).collect();
    let input = [
        ("--query", case.query.map_or(Value::Null, Value::from)),
        ("--no-interaction", Value::Bool(true)),
        ("--set-prop", list(&set)),
        ("--remove-prop", list(case.remove_prop)),
        ("--add-mixin", list(case.add_mixin)),
        ("--remove-mixin", list(case.remove_mixin)),
    ];
    let mut application = mocks.application(NodesUpdateCommand::command());
    match case.exception {
        Some(class) => {
            let error = execute_command_error(&mut application, "phpcr:nodes:update", &input);
            // `InvalidOptionException` extends `\InvalidArgumentException`.
            let actual = error.class();
            let actual =
                if actual == "Symfony\\Component\\Console\\Exception\\InvalidOptionException" {
                    "InvalidArgumentException"
                } else {
                    actual
                };
            assert_eq!(actual, class);
        }
        None => {
            execute_command(&mut application, "phpcr:nodes:update", &input, 0);
        }
    }
}

/// PHP runs the text as code; here the program tells the helper which
/// closure it stands for.
#[test]
fn testApplyClosure() {
    const TEXT: &str =
        "$session->getNodeByIdentifier(\"/foo\"); $node->setProperty(\"foo\", \"bar\");";

    let set_property = NodeClosure::new(|_, node| {
        node.set_property("foo", &Value::from("bar"), None)?;
        Ok(())
    });
    let args = [
        ("--query", Value::from("SELECT foo FROM bar")),
        ("--no-interaction", Value::Bool(true)),
        (
            "--apply-closure",
            Value::Array(PhpArray::list([
                Value::from(TEXT),
                set_property.into_value(),
            ])),
        ),
    ];

    let mut node = MockNode::new();
    node.expect_set_property()
        .times(2)
        .withf(|name, value, _| name == "foo" && value.identical(&Value::from("bar")))
        .returning(|_, _, _| Ok(Arc::new(MockProperty::new())));
    let mut mocks = Mocks::default();
    setup_query_manager(&mut mocks, "SELECT foo FROM bar", node);
    mocks
        .session
        .expect_get_node_by_identifier()
        .times(1)
        .withf(|id| id == "/foo")
        .returning(|_| Ok(Arc::new(MockNode::new())));

    let mut application = mocks.application_with(NodesUpdateCommand::command(), |session| {
        PhpcrHelper::new(session).with_closure(
            TEXT,
            NodeClosure::new(|session, node| {
                session.get_node_by_identifier("/foo")?;
                node.set_property("foo", &Value::from("bar"), None)?;
                Ok(())
            }),
        )
    });
    execute_command(&mut application, "phpcr:nodes:update", &args, 0);
}

/// Not in upstream: a text that the program did not give to the helper.
#[test]
fn an_unknown_closure_text_is_an_error() {
    let mut mocks = Mocks::default();
    setup_query_manager(&mut mocks, "SELECT foo FROM bar", MockNode::new());
    let mut application = mocks.application(NodesUpdateCommand::command());
    let args = [
        ("--query", Value::from("SELECT foo FROM bar")),
        ("--no-interaction", Value::Bool(true)),
        ("--apply-closure", list(&["$node->remove();"])),
    ];
    let error = execute_command_error(&mut application, "phpcr:nodes:update", &args);
    assert_eq!(error.class(), "RuntimeException");
}
