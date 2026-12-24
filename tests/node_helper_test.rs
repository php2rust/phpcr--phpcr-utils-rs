//! Port of tests/PHPCR/Tests/Util/NodeHelperTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/NodeHelperTest.php

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use php2rs_compatibility_tools::value as php_value;
use php2rs_phpcr_phpcr::RepositoryException;
use php2rs_phpcr_phpcr::mocks::MockNode;
use php2rs_phpcr_phpcr_utils::NodeHelper;

use crate::support::{strings, throws};

fn generate(hint: Option<&str>) -> Result<String, php_value::Thrown> {
    let namespaces = [("a", "http://phpcr"), ("b", "http://jcr")]
        .map(|(prefix, uri)| (prefix.to_owned(), uri.to_owned()));
    NodeHelper::generate_auto_node_name(&strings(&["a:x", "b:y", "c"]), &namespaces, "a", hint)
}

#[test]
fn testGenerateAutoNodeNameNoHint() {
    let result = generate(None).unwrap();
    assert!(result.starts_with("a:"), "{result}");
}

#[test]
fn testGenerateAutoNodeName() {
    for (hint, expect) in [
        ("", None),
        (":", None),
        ("{}", None),
        ("b:", Some("b:")),
        ("{http://jcr}", Some("b:")),
        ("b:z", Some("b:z")),
        ("{http://phpcr}bar", Some("a:bar")),
    ] {
        let result = generate(Some(hint)).unwrap();
        match expect {
            None => assert!(!result.contains(':'), "{hint}: {result}"),
            Some(expect) => assert!(result.starts_with(expect), "{hint}: {result}"),
        }
    }
}

#[test]
fn testGenerateAutoNodeNameInvalid() {
    for hint in [
        "::",
        "a", // no colon
        "a:foo:",
        "{foo",
        "x:",           // not an existing namespace prefix
        "{http://xy}",  // not an existing namespace uri
        "x:a",          // not an existing namespace prefix with a local name prefix
        "{http://xy}a", // not an existing namespace uri with a local name prefix
    ] {
        throws::<RepositoryException>(generate(Some(hint)));
    }
}

#[test]
fn testIsSystemItem() {
    let node = |depth: i64, name: Option<&'static str>| {
        let mut node = MockNode::new();
        node.expect_get_depth()
            .times(1)
            .returning(move || Ok(depth));
        if let Some(name) = name {
            node.expect_get_name()
                .times(1)
                .returning(move || Ok(name.to_owned()));
        }
        node
    };

    assert!(NodeHelper::is_system_item(&node(0, Some("jcr:root"))).unwrap());
    assert!(NodeHelper::is_system_item(&node(1, Some("jcr:system"))).unwrap());
    // this is NOT in the jcr namespace
    assert!(!NodeHelper::is_system_item(&node(1, Some("jcrname"))).unwrap());
    assert!(!NodeHelper::is_system_item(&node(2, None)).unwrap());
}

#[track_caller]
fn assert_reorders(old: &[&str], new: &[&str], expected: &[(&str, Option<&str>)]) {
    let reorders = NodeHelper::calculate_order_before(&strings(old), &strings(new)).unwrap();
    let reorders: BTreeMap<_, _> = reorders
        .iter()
        .map(|(name, before)| (name.as_str(), before.as_deref()))
        .collect();
    assert_eq!(reorders, expected.iter().copied().collect());
}

#[test]
fn testCalculateOrderBeforeSwapLast() {
    assert_reorders(
        &["one", "two", "three", "four"],
        &["one", "two", "four", "three"],
        // TODO of upstream: 'two' is an unnecessary but harmless NOOP
        &[("three", None), ("two", Some("four"))],
    );
}

#[test]
fn testCalculateOrderBeforeSwap() {
    assert_reorders(
        &["one", "two", "three", "four"],
        &["one", "four", "three", "two"],
        &[("three", Some("two")), ("two", None)],
    );
}

#[test]
fn testCalculateOrderBeforeReverse() {
    assert_reorders(
        &["one", "two", "three", "four"],
        &["four", "three", "two", "one"],
        &[("three", Some("two")), ("two", Some("one")), ("one", None)],
    );
}

#[test]
fn testCalculateOrderBeforeDeleted() {
    assert_reorders(
        &["one", "two", "three", "four"],
        &["one", "three", "two"],
        // TODO of upstream: 'one' is an unnecessary but harmless NOOP
        &[("two", None), ("one", Some("three"))],
    );
}

#[test]
fn testBenchmarkOrderBeforeArray() {
    let nodes: Vec<String> = (0..100_000).map(|i| format!("test{i}")).collect();
    let start = Instant::now();
    NodeHelper::order_before_array("test250", Some("test750"), &nodes).unwrap();
    assert!(start.elapsed() < Duration::from_secs(1));
}
