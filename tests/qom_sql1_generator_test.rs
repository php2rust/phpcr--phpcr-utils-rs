//! Port of tests/PHPCR/Tests/Util/QOM/Sql1GeneratorTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/QOM/Sql1GeneratorTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr_utils::ValueConverter;
use php2rs_phpcr_phpcr_utils::qom::{BaseSqlGenerator, Sql1Generator};

use crate::support::{date, strings};

/// `setUp()`.
const fn generator() -> Sql1Generator {
    Sql1Generator::new(ValueConverter)
}

#[track_caller]
fn assert_literal(value: impl Into<Value>, expected: &str) {
    assert_eq!(generator().eval_literal(&value.into()).unwrap(), expected);
}

#[test]
fn testLiteral() {
    assert_literal("Foobar", "'Foobar'");
}

#[test]
fn testDateTimeLiteral() {
    assert_literal(
        date("2011-12-23T00:00:00.000+00:00"),
        "TIMESTAMP '2011-12-23T00:00:00.000+00:00'",
    );
}

#[test]
fn testBoolLiteral() {
    assert_literal(true, "'true'");
}

#[test]
fn testLongLiteral() {
    assert_literal(11, "11");
}

#[test]
fn testDoubleLiteral() {
    assert_literal(11.0, "11.0");
}

#[test]
fn testChildNode() {
    let generator = generator();
    assert_eq!(
        generator.eval_child_node("/", None),
        "jcr:path LIKE '/%' AND NOT jcr:path LIKE '/%/%'"
    );
    assert_eq!(
        generator.eval_child_node("/foo/bar/baz", None),
        "jcr:path LIKE '/foo[%]/bar[%]/baz[%]/%' AND NOT jcr:path LIKE '/foo[%]/bar[%]/baz[%]/%/%'"
    );
}

#[test]
fn testDescendantNode() {
    let generator = generator();
    assert_eq!(
        generator.eval_descendant_node("/", None),
        "jcr:path LIKE '/%'"
    );
    assert_eq!(
        generator.eval_descendant_node("/foo/bar/baz", None),
        "jcr:path LIKE '/foo[%]/bar[%]/baz[%]/%'"
    );
}

#[test]
fn testPopertyExistence() {
    assert_eq!(
        generator().eval_property_existence(None, "foo"),
        "foo IS NOT NULL"
    );
}

#[test]
fn testFullTextSearch() {
    let generator = generator();
    assert_eq!(
        generator.eval_full_text_search("", "'foo'", None),
        "CONTAINS(*, 'foo')"
    );
    assert_eq!(
        generator.eval_full_text_search("", "'foo'", Some("bar")),
        "CONTAINS(bar, 'foo')"
    );
}

#[test]
fn testColumns() {
    let generator = generator();
    assert_eq!(generator.eval_columns(&[]), "s");
    assert_eq!(
        generator.eval_columns(&strings(&["bar", "foo"])),
        "bar, foo"
    );
}

#[test]
fn testPropertyValue() {
    assert_eq!(generator().eval_property_value("foo", None), "foo");
}
