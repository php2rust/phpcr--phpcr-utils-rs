//! Port of tests/PHPCR/Tests/Util/CND/Scanner/TokenTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/CND/Scanner/TokenTest.php

use php2rs_phpcr_phpcr_utils::cnd::scanner::Token;

/// `setUp()`.
fn token() -> Token {
    Token::new(123, "foobar")
}

#[test]
fn testConstruct() {
    assert_eq!(token().get_type(), 123);
    assert_eq!(token().get_data().as_bytes(), b"foobar");
}

#[test]
fn testGetData() {
    assert_eq!(token().get_data().as_bytes(), b"foobar");
}

#[test]
fn testGetType() {
    assert_eq!(token().get_type(), 123);
}

#[test]
fn testToString() {
    assert_eq!(token().to_string(), "TOKEN(123, 'foobar', 0, 0)");
}
