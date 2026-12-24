//! Port of tests/PHPCR/Tests/Util/QOM/Sql2ToQomQueryConverterTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/QOM/Sql2ToQomQueryConverterTest.php

use std::sync::Arc;

use php2rs_phpcr_phpcr::mocks::MockQueryObjectModelFactory;
use php2rs_phpcr_phpcr::query::InvalidQueryException;
use php2rs_phpcr_phpcr::query::qom::QueryObjectModelFactoryInterface;
use php2rs_phpcr_phpcr_utils::ValueConverter;
use php2rs_phpcr_phpcr_utils::qom::{
    BaseQomToSqlQueryConverter, QomToSql2QueryConverter, Sql2Generator, Sql2ToQomQueryConverter,
};

use crate::qom_support::Factory;
use crate::support::throws;

/// In PHP, a subclass of the converter calls its protected methods.
#[test]
fn parser_reads_the_parts_of_another_statement() {
    let converter = Sql2ToQomQueryConverter::new(Arc::new(Factory), None);
    let mut parser = converter
        .parser("UPDATE [nt:base] AS a SET a.title = 'New' WHERE a.x = 1 AND NOT a.y = 2")
        .expect("the tokens");
    parser.scanner.expect_token("UPDATE", true).expect("UPDATE");
    let source = parser.parse_source().expect("a source");
    parser.scanner.expect_token("SET", true).expect("SET");
    let column = parser.scan_column();
    assert_eq!(
        column,
        (Some("a".to_owned()), "title".to_owned(), "title".to_owned())
    );
    parser.scanner.expect_token("=", true).expect("=");
    let value = parser.parse_literal_value().expect("a literal");
    assert!(value.identical(&"New".into()), "{value:?}");
    parser.scanner.expect_token("WHERE", true).expect("WHERE");
    let constraint = parser.parse_constraint().expect("a constraint");
    assert_eq!(parser.scanner.lookup_next_token(0), "");

    let query = Factory
        .create_query(&source, Some(&constraint), &[], &[])
        .expect("a query");
    let sql2 = QomToSql2QueryConverter::new(Sql2Generator::new(ValueConverter))
        .convert(&*query)
        .expect("a statement");
    assert_eq!(
        sql2,
        "SELECT * FROM [nt:base] AS a WHERE (a.[x] = CAST('1' AS LONG) AND (NOT a.[y] = CAST('2' AS LONG)))"
    );
}

#[test]
fn testInvalid() {
    let converter = Sql2ToQomQueryConverter::new(
        Arc::new(MockQueryObjectModelFactory::new()),
        Some(ValueConverter),
    );
    let thrown =
        throws::<InvalidQueryException>(converter.parse("SELECTING WITH AN INVALID QUERY"));
    assert!(
        thrown
            .message
            .to_string_lossy()
            .contains("Error parsing query"),
        "{thrown:?}"
    );
}
