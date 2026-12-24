//! The small tree of nodes in `oracle/recorders/phpcr_utils.php`.
//!
//! Upstream: none

use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Value};
use php2rs_phpcr_phpcr::mocks::{MockNode, MockProperty};
use php2rs_phpcr_phpcr::{
    Item, NodeInterface, OneOrMany, PropertyInterface, PropertyType, named_items, node_value,
};

fn property(
    depth: i64,
    name: &'static str,
    r#type: i64,
    text: OneOrMany<PhpString>,
    value: Value,
) -> Arc<dyn PropertyInterface> {
    Arc::new_cyclic(|this: &Weak<MockProperty>| {
        let this = Weak::clone(this);
        let mut property = MockProperty::new();
        property
            .expect_get_name()
            .returning(move || Ok(name.to_owned()));
        property.expect_get_depth().returning(move || Ok(depth));
        property.expect_get_type().returning(move || Ok(r#type));
        property
            .expect_get_string()
            .returning(move || Ok(text.clone()));
        property
            .expect_get_value()
            .returning(move || Ok(value.clone()));
        property
            .expect_accept()
            .returning(move |visitor| visitor.visit(&Item::Property(this.upgrade().unwrap())));
        property
    })
}

fn node(
    depth: i64,
    name: &'static str,
    path: &'static str,
    properties: Vec<Arc<dyn PropertyInterface>>,
    nodes: Vec<Arc<dyn NodeInterface>>,
) -> Arc<dyn NodeInterface> {
    Arc::new_cyclic(|this: &Weak<MockNode>| {
        let this = Weak::clone(this);
        let mut node = MockNode::new();
        node.expect_get_name()
            .returning(move || Ok(name.to_owned()));
        node.expect_get_path()
            .returning(move || Ok(path.to_owned()));
        node.expect_get_depth().returning(move || Ok(depth));
        node.expect_get_identifier()
            .returning(move || Ok(format!("id-{name}")));
        node.expect_get_properties().returning(move |_| {
            Ok(named_items(
                properties
                    .iter()
                    .map(|property| (property.get_name().unwrap(), Arc::clone(property)))
                    .collect(),
            ))
        });
        node.expect_get_nodes().returning(move |_, _| {
            Ok(named_items(
                nodes
                    .iter()
                    .map(|node| (node.get_name().unwrap(), Arc::clone(node)))
                    .collect(),
            ))
        });
        node.expect_accept()
            .returning(move |visitor| visitor.visit(&Item::Node(this.upgrade().unwrap())));
        node
    })
}

fn one(text: &str) -> OneOrMany<PhpString> {
    OneOrMany::One(PhpString::from(text))
}

fn many<const N: usize>(texts: [&str; N]) -> OneOrMany<PhpString> {
    OneOrMany::Many(texts.map(PhpString::from).into())
}

/// `$start`: the node `/a`.
pub fn start() -> Arc<dyn NodeInterface> {
    let target = node_value(node(1, "target", "/target", vec![], vec![]));
    let targets = Value::Array(PhpArray::list([target.clone(), target.clone()]));
    let string = |name, text| property(2, name, PropertyType::STRING, text, Value::Null);
    let leaf = node(
        3,
        "c",
        "/a/b/c",
        vec![property(
            4,
            "deep",
            PropertyType::STRING,
            one("x"),
            Value::Null,
        )],
        vec![],
    );
    let number = property(3, "n", PropertyType::LONG, one("5"), Value::Null);
    node(
        1,
        "a",
        "/a",
        vec![
            property(
                2,
                "jcr:primaryType",
                PropertyType::NAME,
                one("nt:unstructured"),
                Value::Null,
            ),
            string("title", one("one\ttwo\nthree")),
            string("long", one(&"0123456789".repeat(13))),
            string("list", many(["x", "y z"])),
            property(
                2,
                "refs",
                PropertyType::REFERENCE,
                many(["id-1", "id-2"]),
                targets,
            ),
            property(2, "ref", PropertyType::WEAKREFERENCE, one("id-1"), target),
        ],
        vec![
            node(2, "b", "/a/b", vec![number], vec![leaf]),
            node(2, "jcr:system", "/a/jcr:system", vec![], vec![]),
            node(2, "rep:policy", "/a/rep:policy", vec![], vec![]),
        ],
    )
}

/// `$root`: the root node.
#[cfg(feature = "console")]
pub fn root() -> Arc<dyn NodeInterface> {
    node(
        0,
        "",
        "/",
        vec![],
        vec![
            node(1, "jcr:system", "/jcr:system", vec![], vec![]),
            node(1, "x", "/x", vec![], vec![]),
        ],
    )
}
