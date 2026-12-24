//! Port of tests/PHPCR/Tests/Util/ValueConverterTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/ValueConverterTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::date::object::DateTime;
use php2rs_compatibility_tools::value::stream::{Resource, stream_get_contents, temp_stream};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, datetime};
use php2rs_phpcr_phpcr::mocks::MockNode;
use php2rs_phpcr_phpcr::{PropertyType, RepositoryException, ValueFormatException, node_value};
use php2rs_phpcr_phpcr_utils::ValueConverter;

use crate::support::{date, throws};

/// The `$this` that upstream gives as a value: an object of a class that the
/// converter does not know.
#[derive(Debug)]
struct ValueConverterTest;

impl PhpObject for ValueConverterTest {
    fn class(&self) -> &'static str {
        "PHPCR\\Tests\\Util\\ValueConverterTest"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

fn this() -> Value {
    Value::new_object(ValueConverterTest)
}

fn convert(value: &Value, r#type: i64, src_type: i64) -> Result<Value, Thrown> {
    ValueConverter.convert_type(value, r#type, src_type)
}

/// The timestamp of a `\DateTime`: the result of a conversion, or a date that
/// a test makes.
#[track_caller]
fn timestamp(value: &Value) -> i64 {
    let object = value.as_object().unwrap();
    object.downcast_ref::<datetime::DateTime>().map_or_else(
        || {
            object
                .downcast_ref::<DateTime>()
                .unwrap()
                .get()
                .get_timestamp()
        },
        |date| date.get().timestamp(),
    )
}

/// `stream_get_contents()` of the result of a conversion.
#[track_caller]
fn contents(value: &Value) -> String {
    let Value::Resource(stream) = value else {
        panic!("a stream expected, got {value:?}");
    };
    contents_of(stream)
}

fn contents_of(stream: &Resource) -> String {
    let contents = stream_get_contents(stream, None, -1).unwrap().unwrap();
    contents.to_string_lossy().into_owned()
}

#[test]
#[expect(clippy::too_many_lines, reason = "the matrix of upstream")]
fn testConvertType() {
    let of = |text: &[u8]| Value::Resource(temp_stream(text));
    let stream = of(b"test string");
    let date_stream = of(b"17.12.2010  GMT");
    let number_stream = of(b"123.456");
    let name_stream = of(b"test");
    let uuid_stream = of(b"38b7cf18-c417-477a-af0b-c1e92a290c9a");
    let datetime_long = DateTime::object(DateTimeImmutable::create_from_timestamp(123).unwrap());
    let datetime_long_text = "1970-01-01T00:02:03.000+00:00".to_owned();
    let mut node = MockNode::new();
    node.expect_get_identifier()
        .returning(|| Ok("38b7cf18-c417-477a-af0b-c1e92a290c9a".to_owned()));
    node.expect_is_node_type()
        .withf(|name| name == "mix:referenceable")
        .returning(|_| Ok(true));
    let node = node_value(Arc::new(node));
    let object = this();

    #[rustfmt::skip]
    let matrix = [
        // String to...
        (&Value::from("test string"), PropertyType::STRING, &Value::from("test string"), PropertyType::STRING),
        (&Value::from("test string"), PropertyType::STRING, &Value::Int(0), PropertyType::LONG),
        (&Value::from("378.37"), PropertyType::STRING, &Value::Int(378), PropertyType::LONG),
        (&Value::from("test string"), PropertyType::STRING, &Value::Float(0.0), PropertyType::DOUBLE),
        (&Value::from("249.39"), PropertyType::STRING, &Value::Float(249.39), PropertyType::DOUBLE),
        (&Value::from("test string"), PropertyType::STRING, &Value::Null, PropertyType::DATE),
        (&Value::from("17.12.2010 GMT"), PropertyType::STRING, &date("17.12.2010 GMT"), PropertyType::DATE),
        (&Value::from("test string"), PropertyType::STRING, &Value::Bool(true), PropertyType::BOOLEAN),
        (&Value::from("false"), PropertyType::STRING, &Value::Bool(true), PropertyType::BOOLEAN),
        (&Value::from(""), PropertyType::STRING, &Value::Bool(false), PropertyType::BOOLEAN),
        (&Value::from("test"), PropertyType::STRING, &Value::from("test"), PropertyType::NAME),
        (&Value::from("test space"), PropertyType::STRING, &Value::from("test space"), PropertyType::NAME),
        (&Value::from("../the/node"), PropertyType::STRING, &Value::from("../the/node"), PropertyType::PATH),
        (&Value::from("../the space/node"), PropertyType::STRING, &Value::from("../the space/node"), PropertyType::PATH),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::STRING, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        // TODO: should we move UUIDHelper to phpcr so we can check in PropertyType? ['test string', PropertyType::STRING, null, PropertyType::REFERENCE],
        (&Value::from(""), PropertyType::STRING, &Value::Null, PropertyType::REFERENCE),
        (&Value::from("http://phpcr.github.com/"), PropertyType::STRING, &Value::from("http://phpcr.github.com/"), PropertyType::URI),
        // up to the decimal functions to validate
        (&Value::from("test string"), PropertyType::STRING, &Value::from("test string"), PropertyType::DECIMAL),
        // Stream to...
        (&stream, PropertyType::BINARY, &Value::from("test string"), PropertyType::STRING),
        (&stream, PropertyType::BINARY, &Value::Int(0), PropertyType::LONG),
        (&number_stream, PropertyType::BINARY, &Value::Int(123), PropertyType::LONG),
        (&stream, PropertyType::BINARY, &Value::Float(0.0), PropertyType::DOUBLE),
        (&number_stream, PropertyType::BINARY, &Value::Float(123.456), PropertyType::DOUBLE),
        (&stream, PropertyType::BINARY, &Value::Null, PropertyType::DATE),
        (&date_stream, PropertyType::BINARY, &date("17.12.2010 GMT"), PropertyType::DATE),
        (&stream, PropertyType::BINARY, &Value::Bool(true), PropertyType::BOOLEAN),
        (&name_stream, PropertyType::BINARY, &Value::from("test"), PropertyType::NAME),
        // TODO: should we move UUIDHelper to phpcr so we can check in PropertyType? [$stream, PropertyType::STRING, null, PropertyType::REFERENCE],
        (&uuid_stream, PropertyType::BINARY, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        // up to the decimal functions to validate
        (&stream, PropertyType::BINARY, &Value::from("test string"), PropertyType::DECIMAL),
        // Invalid stream resource
        (&stream, PropertyType::DECIMAL, &Value::Null, PropertyType::STRING),
        // Long to...
        (&Value::Int(123), PropertyType::LONG, &Value::from("123"), PropertyType::STRING),
        (&Value::Int(123), PropertyType::LONG, &Value::Int(123), PropertyType::LONG),
        (&Value::Int(123), PropertyType::LONG, &Value::Float(123.0), PropertyType::DOUBLE),
        (&Value::Int(123), PropertyType::LONG, &datetime_long, PropertyType::DATE),
        (&Value::Int(123), PropertyType::LONG, &Value::Bool(true), PropertyType::BOOLEAN),
        (&Value::Int(0), PropertyType::LONG, &Value::Bool(false), PropertyType::BOOLEAN),
        (&Value::Int(123), PropertyType::LONG, &Value::Null, PropertyType::NAME),
        (&Value::Int(123), PropertyType::LONG, &Value::Null, PropertyType::PATH),
        (&Value::Int(123), PropertyType::LONG, &Value::Null, PropertyType::REFERENCE),
        (&Value::Int(123), PropertyType::LONG, &Value::Null, PropertyType::URI),
        (&Value::Int(123), PropertyType::LONG, &Value::from("123"), PropertyType::DECIMAL),
        // Double to...
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::from("123.1"), PropertyType::STRING),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::Int(123), PropertyType::LONG),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::Float(123.1), PropertyType::DOUBLE),
        (&Value::Float(123.1), PropertyType::DOUBLE, &datetime_long, PropertyType::DATE),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::Bool(true), PropertyType::BOOLEAN),
        (&Value::Float(0.0), PropertyType::DOUBLE, &Value::Bool(false), PropertyType::BOOLEAN),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::Null, PropertyType::NAME),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::Null, PropertyType::PATH),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::Null, PropertyType::REFERENCE),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::Null, PropertyType::URI),
        (&Value::Float(123.1), PropertyType::DOUBLE, &Value::from("123.1"), PropertyType::DECIMAL),
        // Date to...
        (&datetime_long, PropertyType::DATE, &Value::from(datetime_long_text.as_str()), PropertyType::STRING),
        (&datetime_long, PropertyType::DATE, &Value::Int(123), PropertyType::LONG),
        (&datetime_long, PropertyType::DATE, &Value::Float(123.0), PropertyType::DOUBLE),
        (&datetime_long, PropertyType::DATE, &datetime_long, PropertyType::DATE),
        (&datetime_long, PropertyType::DATE, &Value::Bool(true), PropertyType::BOOLEAN),
        (&datetime_long, PropertyType::DATE, &Value::Null, PropertyType::NAME),
        (&datetime_long, PropertyType::DATE, &Value::Null, PropertyType::PATH),
        (&datetime_long, PropertyType::DATE, &Value::Null, PropertyType::REFERENCE),
        (&datetime_long, PropertyType::DATE, &Value::Null, PropertyType::URI),
        (&datetime_long, PropertyType::DATE, &Value::from("123"), PropertyType::DECIMAL),
        // Boolean to...
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::from("1"), PropertyType::STRING),
        (&Value::Bool(false), PropertyType::BOOLEAN, &Value::from(""), PropertyType::STRING),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Null, PropertyType::DATE),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Int(1), PropertyType::LONG),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Float(1.0), PropertyType::DOUBLE),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Bool(true), PropertyType::BOOLEAN),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Null, PropertyType::NAME),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Null, PropertyType::PATH),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Null, PropertyType::REFERENCE),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::Null, PropertyType::URI),
        (&Value::Bool(true), PropertyType::BOOLEAN, &Value::from("1"), PropertyType::DECIMAL),
        (&Value::Bool(false), PropertyType::BOOLEAN, &Value::from(""), PropertyType::DECIMAL),
        // Name to...
        (&Value::from("name"), PropertyType::NAME, &Value::from("name"), PropertyType::STRING),
        (&Value::from("name"), PropertyType::NAME, &Value::Null, PropertyType::DATE),
        (&Value::from("name"), PropertyType::NAME, &Value::Null, PropertyType::LONG),
        (&Value::from("name"), PropertyType::NAME, &Value::Null, PropertyType::DOUBLE),
        (&Value::from("name"), PropertyType::NAME, &Value::Null, PropertyType::BOOLEAN),
        (&Value::from("name"), PropertyType::NAME, &Value::from("name"), PropertyType::NAME),
        (&Value::from("name"), PropertyType::NAME, &Value::from("name"), PropertyType::PATH),
        (&Value::from("name"), PropertyType::NAME, &Value::Null, PropertyType::REFERENCE),
        (&Value::from("name"), PropertyType::NAME, &Value::from("../name"), PropertyType::URI),
        (&Value::from("näme"), PropertyType::NAME, &Value::from("../n%C3%A4me"), PropertyType::URI),
        (&Value::from("name"), PropertyType::NAME, &Value::Null, PropertyType::DECIMAL),
        // Path to...
        (&Value::from("../test/path"), PropertyType::PATH, &Value::from("../test/path"), PropertyType::STRING),
        (&Value::from("../test/path"), PropertyType::PATH, &Value::Null, PropertyType::DATE),
        (&Value::from("../test/path"), PropertyType::PATH, &Value::Null, PropertyType::LONG),
        (&Value::from("../test/path"), PropertyType::PATH, &Value::Null, PropertyType::DOUBLE),
        (&Value::from("../test/path"), PropertyType::PATH, &Value::Null, PropertyType::BOOLEAN),
        // TODO: fix ['../test/path', PropertyType::PATH, null, PropertyType::NAME],
        // TODO: fix ['./path', PropertyType::PATH, 'path', PropertyType::NAME],
        (&Value::from("../test/path"), PropertyType::PATH, &Value::from("../test/path"), PropertyType::PATH),
        (&Value::from("../test/path"), PropertyType::PATH, &Value::Null, PropertyType::REFERENCE),
        (&Value::from("../test/path"), PropertyType::PATH, &Value::from("../test/path"), PropertyType::URI),
        (&Value::from("../test/päth"), PropertyType::PATH, &Value::from("../test/p%C3%A4th"), PropertyType::URI),
        (&Value::from("test"), PropertyType::PATH, &Value::from("./test"), PropertyType::URI),
        (&Value::from("../test/path"), PropertyType::PATH, &Value::Null, PropertyType::DECIMAL),
        // Reference to...
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::STRING),
        (&node, PropertyType::REFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::STRING),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        (&node, PropertyType::REFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::DATE),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::DATE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::LONG),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::LONG),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::DOUBLE),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::DOUBLE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::BOOLEAN),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::BOOLEAN),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::NAME),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::NAME),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::PATH),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::PATH),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::URI),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::URI),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE, &Value::Null, PropertyType::DECIMAL),
        (&node, PropertyType::REFERENCE, &Value::Null, PropertyType::DECIMAL),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::STRING),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::BINARY),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::DATE),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::LONG),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::DOUBLE),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::BOOLEAN),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::NAME),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::PATH),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::URI),
        (&object, PropertyType::REFERENCE, &Value::Null, PropertyType::DECIMAL),
        // Weak to...
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::STRING),
        (&node, PropertyType::WEAKREFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::STRING),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        (&node, PropertyType::WEAKREFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::DATE),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::DATE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::LONG),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::LONG),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::DOUBLE),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::DOUBLE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::BOOLEAN),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::BOOLEAN),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::NAME),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::NAME),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::PATH),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::PATH),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::URI),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::URI),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::REFERENCE),
        (&Value::from("38b7cf18-c417-477a-af0b-c1e92a290c9a"), PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::DECIMAL),
        (&node, PropertyType::WEAKREFERENCE, &Value::Null, PropertyType::DECIMAL),
        // uri to...
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::STRING),
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::Null, PropertyType::DATE),
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::Null, PropertyType::LONG),
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::Null, PropertyType::DOUBLE),
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::Null, PropertyType::BOOLEAN),
        // TODO: fix ['http://phpcr.githbub.com/doc/html', PropertyType::URI, null, PropertyType::NAME],
        // TODO: fix ['http://phpcr.githbub.com/doc/html', PropertyType::URI, null, PropertyType::PATH],
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::Null, PropertyType::REFERENCE),
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI),
        (&Value::from("http://phpcr.githbub.com/doc/html"), PropertyType::URI, &Value::Null, PropertyType::DECIMAL),
        // decimal to...
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::from("123.4"), PropertyType::STRING),
        (&Value::from("123.4"), PropertyType::DECIMAL, &datetime_long, PropertyType::DATE),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::Int(123), PropertyType::LONG),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::Float(123.4), PropertyType::DOUBLE),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::Bool(true), PropertyType::BOOLEAN),
        (&Value::from("0"), PropertyType::DECIMAL, &Value::Bool(false), PropertyType::BOOLEAN),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::Null, PropertyType::NAME),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::Null, PropertyType::PATH),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::Null, PropertyType::URI),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::Null, PropertyType::REFERENCE),
        (&Value::from("123.4"), PropertyType::DECIMAL, &Value::from("123.4"), PropertyType::DECIMAL),
    ];

    for (value, src_type, expected, target_type) in matrix {
        let case = format!("{value:?} from {src_type} to {target_type}");
        let result = convert(value, target_type, src_type);
        match expected {
            Value::Null => {
                throws::<ValueFormatException>(result);
            }
            Value::Object(_) => {
                assert_eq!(timestamp(expected), timestamp(&result.unwrap()), "{case}");
            }
            expected => {
                let result = result.unwrap();
                assert!(expected.identical(&result), "{case}: {result:?}");
            }
        }
    }
}

#[test]
fn testConvertTypeToBinary() {
    let text = Value::from("test string");
    let stream = convert(&text, PropertyType::BINARY, PropertyType::UNDEFINED).unwrap();
    assert_eq!(contents(&stream), "test string");

    let stream = convert(&text, PropertyType::BINARY, PropertyType::BINARY).unwrap();
    assert_eq!(contents(&stream), "test string");

    let day = date("20.12.2012");
    let stream = convert(&day, PropertyType::BINARY, PropertyType::UNDEFINED).unwrap();
    let read_date = date(&contents(&stream));
    assert_eq!(timestamp(&day), timestamp(&read_date));

    let stream = Value::Resource(temp_stream(b"test string"));
    let result = convert(&stream, PropertyType::BINARY, PropertyType::BINARY).unwrap();
    assert_eq!(contents(&result), "test string");
    // if conversion to string works, should be fine for all others
}

#[test]
fn testConvertTypeArray() {
    let dates = PhpArray::list(["2012-01-10", "2012-02-12"].map(Value::from));
    let result = convert(
        &Value::Array(dates),
        PropertyType::DATE,
        PropertyType::STRING,
    )
    .unwrap();
    let days: Vec<String> = result
        .as_array()
        .unwrap()
        .iter()
        .map(|(_, date)| {
            let date = date.as_object().unwrap();
            let date = date.downcast_ref::<datetime::DateTime>().unwrap();
            date.get().format("Y-m-d")
        })
        .collect();
    assert_eq!(days, ["2012-01-10", "2012-02-12"]);

    let empty = Value::Array(PhpArray::new());
    let result = convert(&empty, PropertyType::STRING, PropertyType::NAME).unwrap();
    assert_eq!(result, empty);
}

#[test]
fn testConvertTypeAutodetect() {
    let day = date("2012-10-10");
    let result = convert(&day, PropertyType::STRING, PropertyType::UNDEFINED).unwrap();
    let result = date(&result.as_string().unwrap().to_string_lossy());
    assert_eq!(timestamp(&day), timestamp(&result));

    let text = Value::from("2012-03-13T21:00:55.000+01:00");
    let result = convert(&text, PropertyType::DATE, PropertyType::UNDEFINED).unwrap();
    assert_eq!(timestamp(&result), 1_331_668_855);
}

#[test]
fn testConvertTypeArrayInvalid() {
    let values = Value::Array(PhpArray::list(["a", "b", "c"].map(Value::from)));
    throws::<ValueFormatException>(convert(
        &values,
        PropertyType::NAME,
        PropertyType::REFERENCE,
    ));
}

#[test]
fn testConvertInvalidString() {
    throws::<ValueFormatException>(convert(
        &this(),
        PropertyType::STRING,
        PropertyType::UNDEFINED,
    ));
}

#[test]
fn testConvertInvalidBinary() {
    throws::<ValueFormatException>(convert(
        &this(),
        PropertyType::BINARY,
        PropertyType::UNDEFINED,
    ));
}

#[test]
fn testConvertInvalidDate() {
    throws::<ValueFormatException>(convert(
        &this(),
        PropertyType::DATE,
        PropertyType::UNDEFINED,
    ));
}

#[test]
fn testConvertNewNode() {
    let mut node = MockNode::new();
    node.expect_is_new().never();
    // The mock of PHPUnit gives `false`.
    node.expect_is_node_type().returning(|_| Ok(false));
    node.expect_get_path().returning(|| Ok(String::new()));
    throws::<ValueFormatException>(convert(
        &node_value(Arc::new(node)),
        PropertyType::STRING,
        PropertyType::UNDEFINED,
    ));
}

#[test]
fn testConvertNonRefNode() {
    let mut node = MockNode::new();
    node.expect_is_new().never();
    node.expect_is_node_type()
        .times(1)
        .withf(|name| name == "mix:referenceable")
        .returning(|_| Ok(false));
    node.expect_get_path().returning(|| Ok(String::new()));
    throws::<ValueFormatException>(convert(
        &node_value(Arc::new(node)),
        PropertyType::STRING,
        PropertyType::UNDEFINED,
    ));
}

#[test]
fn testConvertInvalidDateValue() {
    for target_type in [
        PropertyType::STRING,
        PropertyType::LONG,
        PropertyType::DOUBLE,
    ] {
        throws::<RepositoryException>(convert(&Value::from(""), target_type, PropertyType::DATE));
    }
}

#[test]
fn testConvertTypeInvalidTarget() {
    throws::<ValueFormatException>(convert(
        &Value::from("test"),
        PropertyType::UNDEFINED,
        PropertyType::UNDEFINED,
    ));
}
