//! Port of tests/PHPCR/Tests/Util/QOM/Sql2GeneratorTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/QOM/Sql2GeneratorTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr_utils::ValueConverter;
use php2rs_phpcr_phpcr_utils::qom::{BaseSqlGenerator, Sql2Generator};

use crate::support::{date, strings};

/// `setUp()`.
const fn generator() -> Sql2Generator {
    Sql2Generator::new(ValueConverter)
}

#[track_caller]
fn assert_literal(value: impl Into<Value>, expected: &str) {
    assert_eq!(generator().eval_literal(&value.into()).unwrap(), expected);
}

/// From `BaseSqlGeneratorTest`.
#[test]
fn testNot() {
    assert_eq!(generator().eval_not("foo = bar"), "(NOT foo = bar)");
}

#[test]
fn testLiteral() {
    assert_literal("Foobar", "'Foobar'");
}

#[test]
fn testDateTimeLiteral() {
    assert_literal(
        date("2011-12-23T00:00:00.000+00:00"),
        "CAST('2011-12-23T00:00:00.000+00:00' AS DATE)",
    );
}

#[test]
fn testBoolLiteral() {
    assert_literal(true, "CAST('true' AS BOOLEAN)");
}

#[test]
fn testLongLiteral() {
    assert_literal(11, "CAST('11' AS LONG)");
}

#[test]
fn testDoubleLiteral() {
    assert_literal(11.0, "CAST('11' AS DOUBLE)");
}

#[test]
fn testChildNode() {
    assert_eq!(
        generator().eval_child_node("/foo/bar/baz", None),
        "ISCHILDNODE(/foo/bar/baz)"
    );
}

#[test]
fn testDescendantNode() {
    assert_eq!(
        generator().eval_descendant_node("/foo/bar/baz", None),
        "ISDESCENDANTNODE(/foo/bar/baz)"
    );
}

#[test]
fn testPopertyExistence() {
    assert_eq!(
        generator().eval_property_existence(None, "foo"),
        "[foo] IS NOT NULL"
    );
}

#[test]
fn testFullTextSearch() {
    let generator = generator();
    assert_eq!(
        generator.eval_full_text_search("data", "'foo'", None),
        "CONTAINS(data.*, 'foo')"
    );
    assert_eq!(
        generator.eval_full_text_search("data", "'foo'", Some("bar")),
        "CONTAINS(data.[bar], 'foo')"
    );
}

#[test]
fn testColumns() {
    let generator = generator();
    assert_eq!(generator.eval_columns(&[]), "*");
    assert_eq!(
        generator.eval_columns(&strings(&["bar", "foo"])),
        "bar, foo"
    );
}

#[test]
fn testPropertyValue() {
    assert_eq!(generator().eval_property_value("foo", None), "[foo]");
}
