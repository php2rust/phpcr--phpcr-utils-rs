//! The utilities as PHP 8.4.27 answers (`tests/data/phpcr_utils.json`,
//! `oracle/recorders/phpcr_utils.php`).
//!
//! Upstream: none

use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock};

use php2rs_compatibility_tools::value::datetime::DateTime;
use php2rs_compatibility_tools::value::stream::stream_get_contents;
use php2rs_compatibility_tools::value::vectors::{Outcome, decode, outcome};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::mocks::MockNamespaceRegistry;
use php2rs_phpcr_phpcr::node_type::{ItemDefinitionInterface, NodeTypeDefinitionInterface};
use php2rs_phpcr_phpcr::{Item, PropertyType};
use php2rs_phpcr_phpcr_utils::cnd::parser::CndParser;
use php2rs_phpcr_phpcr_utils::cnd::reader::BufferReader;
use php2rs_phpcr_phpcr_utils::cnd::scanner::GenericScanner;
use php2rs_phpcr_phpcr_utils::cnd::scanner::context::DefaultScannerContext;
use php2rs_phpcr_phpcr_utils::cnd::writer::CndWriter;
use php2rs_phpcr_phpcr_utils::qom::{
    BaseQomToSqlQueryConverter, BaseSqlGenerator, QomToSql1QueryConverter, QomToSql2QueryConverter,
    Sql1Generator, Sql2Generator, Sql2Scanner, Sql2ToQomQueryConverter,
};
use php2rs_phpcr_phpcr_utils::{
    NodeHelper, PathHelper, Traversal, TraversingItemVisitor, TraversingItemVisitorHooks,
    UUIDHelper, ValueConverter,
};
use serde_json::Value as Json;

use crate::qom_support::Factory;
use crate::template_support::template_manager;
use crate::tree_support::start;

static DATA: LazyLock<Json> =
    LazyLock::new(|| serde_json::from_str(include_str!("data/phpcr_utils.json")).unwrap());

fn answer(result: Result<Value, Thrown>) -> Outcome {
    match result {
        Ok(value) => Outcome::Value(value),
        Err(thrown) => Outcome::Throws {
            class: thrown.class,
            message: String::from_utf8_lossy(thrown.message.as_bytes()).into_owned(),
        },
    }
}

/// The answer of PHP. An exception names the interface here, and the class
/// that implements it in PHP.
fn expected(recorded: &Json) -> Outcome {
    match outcome(recorded).unwrap() {
        Outcome::Throws { class, message } => {
            let message = message
                .split(", called in ")
                .next()
                .unwrap()
                .replace(
                    "Jackalope\\NodeType\\NodeDefinitionTemplate::",
                    "PHPCR\\NodeType\\NodeDefinitionTemplateInterface::",
                )
                .replace("Jackalope\\", "PHPCR\\")
                .replace(
                    " is not supported by this query language",
                    "Interface is not supported by this query language",
                );
            Outcome::Throws { class, message }
        }
        value @ Outcome::Value(_) => value,
    }
}

/// Compare each case of a group: the last column is the answer of PHP. All
/// differences are in one message.
pub fn check(group: &str, call: impl Fn(&Json) -> Result<Value, Thrown>) {
    let cases = DATA[group].as_array().unwrap();
    assert_ne!(cases.len(), 0);
    let differences: Vec<String> = cases
        .iter()
        .filter_map(|case| {
            let columns = case.as_array().unwrap();
            let expected = expected(columns.last().unwrap());
            let actual = answer(call(case));
            let input = Json::from(&columns[..columns.len() - 1]);
            (actual != expected)
                .then(|| format!("{input}\n  PHP:  {expected:?}\n  Rust: {actual:?}"))
        })
        .collect();
    assert_eq!(
        differences.len(),
        0,
        "{group}: {} of {} differ\n{}",
        differences.len(),
        cases.len(),
        differences[..differences.len().min(80)].join("\n")
    );
}

pub fn list(values: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(PhpArray::list(values))
}

fn texts(values: &[String]) -> Value {
    list(values.iter().map(|value| Value::from(value.as_str())))
}

pub fn optional(text: Option<&str>) -> Value {
    text.map_or(Value::Null, Value::from)
}

fn strings(json: &Json) -> Vec<String> {
    let values = json.as_array().unwrap().iter();
    values.map(|value| text(value).to_owned()).collect()
}

fn text(json: &Json) -> &str {
    json.as_str().unwrap()
}

fn flag(json: &Json) -> bool {
    json.as_bool().unwrap()
}

fn int(json: &Json) -> i64 {
    json.as_i64().unwrap()
}

#[test]
fn paths_as_php() {
    check("valid_absolute_path", |case| {
        PathHelper::assert_valid_absolute_path(
            text(&case[0]),
            flag(&case[1]),
            true,
            &strings(&case[2]),
        )
        .map(Value::from)
    });
    check("valid_absolute_path_no_throw", |case| {
        PathHelper::assert_valid_absolute_path(text(&case[0]), flag(&case[1]), false, &[])
            .map(Value::from)
    });
    check("valid_local_name", |case| {
        PathHelper::assert_valid_local_name(text(&case[0]), true).map(Value::from)
    });
    // PHP gives `false` where Rust has `None`.
    let path = |path: Option<String>| path.map_or(Value::Bool(false), Value::from);
    check("normalize_path", |case| {
        PathHelper::normalize_path(text(&case[0]), flag(&case[1]), true).map(path)
    });
    check("normalize_path_no_throw", |case| {
        PathHelper::normalize_path(text(&case[0]), flag(&case[1]), false).map(path)
    });
    check("absolutize_path", |case| {
        PathHelper::absolutize_path(text(&case[0]), text(&case[1]), false, true).map(path)
    });
    check("relativize_path", |case| {
        PathHelper::relativize_path(text(&case[0]), text(&case[1]), true).map(path)
    });
    check("parent_path", |case| {
        PathHelper::get_parent_path(text(&case[0])).map(Value::from)
    });
    check("node_name", |case| {
        PathHelper::get_node_name(text(&case[0])).map(Value::from)
    });
    check("local_node_name", |case| {
        PathHelper::get_local_node_name(text(&case[0])).map(Value::from)
    });
    check("path_depth", |case| {
        let depth = PathHelper::get_path_depth(text(&case[0]));
        Ok(Value::Int(i64::try_from(depth).unwrap()))
    });
}

#[test]
fn identifiers_and_order_as_php() {
    check("is_uuid", |case| {
        Ok(Value::Bool(UUIDHelper::is_uuid(text(&case[0]))))
    });
    check("calculate_order_before", |case| {
        let reorders = NodeHelper::calculate_order_before(&strings(&case[0]), &strings(&case[1]))?;
        let mut array = PhpArray::new();
        for (name, before) in &reorders {
            array.insert(name.as_str(), optional(before.as_deref()));
        }
        Ok(Value::Array(array))
    });
    check("order_before_array", |case| {
        let nodes = ["a", "b", "c"].map(str::to_owned);
        NodeHelper::order_before_array(text(&case[0]), case[1].as_str(), &nodes)
            .map(|names| texts(&names))
    });
}

/// `plain()` of the recorder.
fn plain(value: &Value) -> Value {
    match value {
        Value::Array(values) => {
            let mut array = PhpArray::new();
            for (key, value) in values.iter() {
                array.insert(key.clone(), plain(value));
            }
            Value::Array(array)
        }
        Value::Resource(stream) => {
            let contents = stream_get_contents(stream, None, -1).unwrap().unwrap();
            Value::from(format!("stream: {}", contents.to_string_lossy()))
        }
        Value::Object(object) => {
            let date = object.downcast_ref::<DateTime>().unwrap().get();
            Value::from(format!("date: {}", date.format("Y-m-d\\TH:i:s.uP")))
        }
        value => value.clone(),
    }
}

#[test]
fn values_as_php() {
    let converter = ValueConverter;
    check("determine_type", |case| {
        converter
            .determine_type(&decode(&case[0]).unwrap(), false)
            .map(Value::Int)
    });
    let mut unsupported = BTreeSet::new();
    let mut differences = Vec::new();
    for case in DATA["convert_type"].as_array().unwrap() {
        let value = decode(&case[0]).unwrap();
        let result = converter.convert_type(&value, int(&case[1]), int(&case[2]));
        match result {
            // The time now.
            Ok(date) if value == Value::from("") && case[1] == PropertyType::DATE => {
                assert!(date.as_object().is_some());
            }
            Err(error) if error.class == "Unsupported" => {
                unsupported.insert(String::from_utf8_lossy(error.message.as_bytes()).into_owned());
            }
            result => {
                let actual = answer(result.map(|value| plain(&value)));
                let expected = expected(&case[3]);
                if actual != expected {
                    differences.push(format!("{case}\n  Rust: {actual:?}"));
                }
            }
        }
    }
    assert_eq!(differences.len(), 0, "{}", differences.join("\n"));
    // The limit in `docs/port.md`.
    let texts: Vec<&str> = unsupported
        .iter()
        .map(|message| message.rsplit("by this port: ").next().unwrap())
        .collect();
    assert_eq!(
        texts,
        [
            "-7",
            "/a/b",
            "12.5",
            "1e3",
            "550e8400-e29b-41d4-a716-446655440000",
            "a",
            "a/b",
            "example.com",
            "http://example.com/a?b=c",
            "jcr:a",
            "urn:x:y",
        ]
    );
}

#[test]
fn cnd_tokens_as_php() {
    check("cnd_scanner", |case| {
        let mut reader = BufferReader::new(text(&case[0]));
        let tokens = GenericScanner::new(DefaultScannerContext::new()).scan(&mut reader)?;
        Ok(list(tokens.iter().map(|token| {
            list([
                Value::Int(token.get_type()),
                Value::String(token.get_data().clone()),
                Value::Int(token.get_line()),
                Value::Int(token.get_row()),
            ])
        })))
    });
}

/// PHP scans a quoted text that does not end again and again.
#[test]
fn a_quoted_text_without_an_end_is_an_error() {
    for text in ["'a", "\"a", "\"a\\\"b\""] {
        let mut reader = BufferReader::new(text);
        let error = GenericScanner::new(DefaultScannerContext::new())
            .scan(&mut reader)
            .unwrap_err();
        assert_eq!(error.class, "PHPCR\\Util\\CND\\Exception\\ScannerException");
    }
}

fn item<T: ItemDefinitionInterface + ?Sized>(definition: &T) -> Vec<Value> {
    vec![
        optional(definition.get_name().as_deref()),
        Value::Bool(definition.is_auto_created()),
        Value::Bool(definition.is_mandatory()),
        Value::Int(definition.get_on_parent_version()),
        Value::Bool(definition.is_protected()),
    ]
}

/// The node type as the recorder writes it.
fn node_type(definition: &dyn NodeTypeDefinitionInterface) -> Value {
    let properties = definition.get_declared_property_definitions();
    let properties = properties.unwrap().into_iter().map(|property| {
        let mut values = item(&*property);
        values.extend([
            Value::Int(property.get_required_type()),
            texts(&property.get_value_constraints().unwrap()),
            list(property.get_default_values().unwrap()),
            Value::Bool(property.is_multiple()),
            texts(&property.get_available_query_operators()),
            Value::Bool(property.is_full_text_searchable()),
            Value::Bool(property.is_query_orderable()),
        ]);
        list(values)
    });
    let children = definition.get_declared_child_node_definitions();
    let children = children.unwrap().into_iter().map(|child| {
        let mut values = item(&*child);
        values.extend([
            child
                .get_required_primary_type_names()
                .map_or(Value::Null, |names| texts(&names)),
            optional(child.get_default_primary_type_name().as_deref()),
            Value::Bool(child.allows_same_name_siblings()),
        ]);
        list(values)
    });
    list([
        optional(definition.get_name().as_deref()),
        texts(&definition.get_declared_supertype_names()),
        Value::Bool(definition.is_abstract()),
        Value::Bool(definition.is_mixin()),
        Value::Bool(definition.has_orderable_child_nodes()),
        Value::Bool(definition.is_queryable()),
        optional(definition.get_primary_item_name().as_deref()),
        list(properties),
        list(children),
    ])
}

#[test]
fn cnd_node_types_as_php() {
    check("cnd", |case| {
        let mut registry = MockNamespaceRegistry::new();
        registry
            .expect_get_uri()
            .returning(|prefix| Ok(format!("http://{prefix}")));
        let definitions =
            CndParser::new(Arc::new(template_manager())).parse_string(text(&case[0]))?;
        let mut namespaces = PhpArray::new();
        for (prefix, uri) in &definitions.namespaces {
            namespaces.insert(prefix.as_str(), Value::from(uri.as_str()));
        }
        let mut node_types = PhpArray::new();
        let mut templates: Vec<Arc<dyn NodeTypeDefinitionInterface>> = Vec::new();
        for (name, template) in definitions.node_types {
            node_types.insert(name.as_str(), node_type(&*template));
            templates.push(template);
        }
        let written = CndWriter::new(Arc::new(registry)).write_string(&templates)?;
        Ok(list([
            Value::Array(namespaces),
            Value::Array(node_types),
            Value::from(written),
        ]))
    });
}

#[test]
fn sql2_tokens_as_php() {
    check("sql2_scanner", |case| {
        let mut scanner = Sql2Scanner::new(text(&case[0]))?;
        let mut tokens = Vec::new();
        loop {
            let token = scanner.fetch_next_token();
            if token.is_empty() {
                return Ok(texts(&tokens));
            }
            tokens.push(token);
        }
    });
}

#[test]
fn queries_as_php() {
    let mut differences = Vec::new();
    let mut compare = |sql2: &str, expected: &Json, actual: Result<String, Thrown>| {
        let expected = self::expected(expected);
        let actual = answer(actual.map(Value::from));
        if expected != actual {
            differences.push(format!("{sql2}\n  PHP:  {expected:?}\n  Rust: {actual:?}"));
        }
    };
    let parser = Sql2ToQomQueryConverter::new(Arc::new(Factory), None);
    for case in DATA["sql2"].as_array().unwrap() {
        let sql2 = text(&case[0]);
        match parser.parse(sql2) {
            Err(error) if case[1].is_null() => {
                compare(sql2, &case[2], Err(error));
            }
            Err(error) => compare(sql2, &case[1], Err(error)),
            Ok(_) if !case[1].is_null() => {
                compare(sql2, &case[1], Ok("no exception".to_owned()));
            }
            Ok(query) => {
                let generator = Sql2Generator::new(ValueConverter);
                let actual = QomToSql2QueryConverter::new(generator).convert(&*query);
                compare(sql2, &case[2], actual);
                let generator = Sql1Generator::new(ValueConverter);
                let actual = QomToSql1QueryConverter::new(generator).convert(&*query);
                compare(sql2, &case[3], actual);
            }
        }
    }
    assert_eq!(differences.len(), 0, "{}", differences.join("\n"));
}

#[test]
fn literals_as_php() {
    check("literal", |case| {
        let value = decode(&case[0]).unwrap();
        assert_eq!(
            answer(
                Sql1Generator::new(ValueConverter)
                    .eval_literal(&value)
                    .map(Value::from)
            ),
            outcome(&case[1]).unwrap(),
            "{value:?}"
        );
        Sql2Generator::new(ValueConverter)
            .eval_literal(&value)
            .map(Value::from)
    });
    check("full_text", |case| {
        let generator = Sql2Generator::new(ValueConverter);
        Ok(Value::from(generator.eval_full_text(text(&case[0]))))
    });
}

/// Upstream has no test for the order of the visits: its `testVisitor()` is a
/// "to do".
#[derive(Debug, Default)]
struct Log(Vec<String>);

impl Log {
    fn add(&mut self, action: &str, item: &Item, depth: i64) -> Result<(), Thrown> {
        let name = match item {
            Item::Node(node) => node.get_name()?,
            Item::Property(property) => property.get_name()?,
        };
        self.0.push(format!("{action} {name} {depth}"));
        Ok(())
    }
}

impl TraversingItemVisitorHooks for Log {
    fn entering(&mut self, _state: &mut Traversal, item: &Item, depth: i64) -> Result<(), Thrown> {
        self.add("enter", item, depth)
    }

    fn leaving(&mut self, _state: &mut Traversal, item: &Item, depth: i64) -> Result<(), Thrown> {
        self.add("leave", item, depth)
    }
}

#[test]
fn traversal_as_php() {
    check("traverse", |case| {
        let mut visitor = TraversingItemVisitor::new(Log::default(), flag(&case[0]), int(&case[1]));
        start().accept(&mut visitor)?;
        Ok(texts(&visitor.hooks().0))
    });
}
