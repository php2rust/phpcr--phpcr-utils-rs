//! Port of tests/PHPCR/Tests/Util/QOM/Sql2ScannerTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/QOM/Sql2ScannerTest.php

use php2rs_phpcr_phpcr::query::InvalidQueryException;
use php2rs_phpcr_phpcr_utils::qom::Sql2Scanner;

use crate::support::throws;

/// `expectTokensFromScanner()`.
#[track_caller]
fn assert_tokens(sql2: &str, expected: &[&str]) {
    let mut scanner = Sql2Scanner::new(sql2).unwrap();
    let mut actual = Vec::new();
    loop {
        let token = scanner.fetch_next_token();
        if token.is_empty() {
            break;
        }
        actual.push(token);
    }
    assert_eq!(actual, expected);
}

#[test]
fn testToken() {
    assert_tokens(
        "SELECT page.* FROM [nt:unstructured] AS page",
        &[
            "SELECT",
            "page",
            ".",
            "*",
            "FROM",
            "[nt:unstructured]",
            "AS",
            "page",
        ],
    );
}

#[test]
fn testStringTokenization() {
    for query in [
        "SELECT page.* FROM [nt:unstructured] AS page WHERE name =\"Hello world\"",
        "SELECT page.* \nFROM [nt:unstructured] AS page \nWHERE name =\"Hello world\"",
    ] {
        assert_tokens(
            query,
            &[
                "SELECT",
                "page",
                ".",
                "*",
                "FROM",
                "[nt:unstructured]",
                "AS",
                "page",
                "WHERE",
                "name",
                "=",
                "\"Hello world\"",
            ],
        );
    }
}

#[test]
fn testEscapingStrings() {
    assert_tokens(
        r#"SELECT page.* FROM [nt:unstructured] AS page WHERE page.quotes = "\"'""#,
        &[
            "SELECT",
            "page",
            ".",
            "*",
            "FROM",
            "[nt:unstructured]",
            "AS",
            "page",
            "WHERE",
            "page",
            ".",
            "quotes",
            "=",
            r#""\"'""#,
        ],
    );
}

#[test]
fn testSQLEscapedStrings() {
    assert_tokens(
        "WHERE page.name = 'Hello, it''s me.'",
        &["WHERE", "page", ".", "name", "=", "'Hello, it''s me.'"],
    );
}

#[test]
fn testSQLEscapedStrings2() {
    assert_tokens(
        "WHERE page.name = 'Hello, it''' AND",
        &["WHERE", "page", ".", "name", "=", "'Hello, it'''", "AND"],
    );
}

#[test]
fn testSquareBrackets() {
    assert_tokens(
        "WHERE ISSAMENODE(file, [\"/home node\"])",
        &["WHERE", "ISSAMENODE", "(", "file", ",", "[/home node]", ")"],
    );
}

#[test]
fn testSquareBracketsWithoutQuotes() {
    assert_tokens(
        "WHERE ISSAMENODE(file, [/home node])",
        &["WHERE", "ISSAMENODE", "(", "file", ",", "[/home node]", ")"],
    );
}

#[test]
fn testTokenizingWithMissingSpaces() {
    assert_tokens("SELECT * AS\"all\"", &["SELECT", "*", "AS", "\"all\""]);
}

#[test]
fn testThrowingErrorOnUnclosedString() {
    throws::<InvalidQueryException>(Sql2Scanner::new(
        "SELECT page.* FROM [nt:unstructured] AS page WHERE name =\"Hello ",
    ));
}
