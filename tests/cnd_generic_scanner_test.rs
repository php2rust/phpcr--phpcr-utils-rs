//! Port of tests/PHPCR/Tests/Util/CND/Scanner/GenericScannerTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/CND/Scanner/GenericScannerTest.php

use std::sync::Arc;

use php2rs_phpcr_phpcr_utils::cnd::reader::FileReader;
use php2rs_phpcr_phpcr_utils::cnd::scanner::context::DefaultScannerContext;
use php2rs_phpcr_phpcr_utils::cnd::scanner::token_filter::{NoNewlinesFilter, NoWhitespacesFilter};
use php2rs_phpcr_phpcr_utils::cnd::scanner::{GenericScanner, GenericToken as Token, TokenQueue};

const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/cnd/TestFile.php");

const NEWLINE: (i64, &str) = (Token::TK_NEWLINE, "");
const SPACE: (i64, &str) = (Token::TK_WHITESPACE, "");

const fn symbol(data: &str) -> (i64, &str) {
    (Token::TK_SYMBOL, data)
}

const fn word(data: &str) -> (i64, &str) {
    (Token::TK_IDENTIFIER, data)
}

const EXPECTED_TOKENS: &[(i64, &str)] = &[
    // <opening php tag>
    symbol("<"),
    symbol("?"),
    word("php"),
    NEWLINE,
    NEWLINE,
    // namespace Test\Foobar;
    word("namespace"),
    SPACE,
    word("Test"),
    symbol("\\"),
    word("Foobar"),
    symbol(";"),
    NEWLINE,
    NEWLINE,
    // class TestClass {
    word("class"),
    SPACE,
    word("TestClass"),
    NEWLINE,
    symbol("{"),
    NEWLINE,
    // /** ... */
    SPACE,
    (Token::TK_COMMENT, "/**\n     * Block comment.\n     */"),
    NEWLINE,
    // public function testMethod($testParam) {
    SPACE,
    word("public"),
    SPACE,
    word("function"),
    SPACE,
    word("testMethod"),
    symbol("("),
    symbol("$"),
    word("testParam"),
    symbol(")"),
    NEWLINE,
    SPACE,
    symbol("{"),
    NEWLINE,
    // // Line comment
    SPACE,
    (Token::TK_COMMENT, "// Line comment"),
    NEWLINE,
    // $string = 'This is a "Test // string"';
    SPACE,
    symbol("$"),
    word("string"),
    SPACE,
    symbol("="),
    SPACE,
    (Token::TK_STRING, "'This is a \"Test // string\"'"),
    symbol(";"),
    NEWLINE,
    // empty line before return
    NEWLINE,
    // return "Test string";
    SPACE,
    word("return"),
    SPACE,
    (Token::TK_STRING, "'Test string'"),
    symbol(";"),
    NEWLINE,
    // }
    SPACE,
    symbol("}"),
    NEWLINE,
    NEWLINE,
    // // String in "comment"
    SPACE,
    (Token::TK_COMMENT, "// String in \"comment\""),
    NEWLINE,
    // }
    symbol("}"),
    NEWLINE,
];

#[track_caller]
fn assert_tokens(expected: &[(i64, &str)], mut queue: TokenQueue) {
    queue.reset();
    for (r#type, data) in expected {
        assert!(
            !queue.is_eof(),
            "There is no more tokens, expected = {data}"
        );
        let token = queue.peek(0).unwrap();
        let actual = token.get_data().to_string_lossy();
        assert_eq!(
            (token.get_type(), actual.trim()),
            (*r#type, *data),
            "Expected token [{}, {data}], found {token}",
            Token::get_type_name(*r#type),
        );
        queue.next();
    }
    assert!(queue.is_eof(), "There are more unexpected tokens.");
}

#[test]
fn testScan() {
    let mut reader = FileReader::new(FILE).unwrap();
    // Test the raw file with newlines and whitespaces
    let mut scanner = GenericScanner::new(DefaultScannerContext::new());
    assert_tokens(EXPECTED_TOKENS, scanner.scan(&mut reader).unwrap());
}

#[test]
fn testFilteredScan() {
    let mut reader = FileReader::new(FILE).unwrap();
    let mut context = DefaultScannerContext::new();
    context.add_token_filter(Arc::new(NoNewlinesFilter::new()));
    context.add_token_filter(Arc::new(NoWhitespacesFilter::new()));
    let mut scanner = GenericScanner::new(context);

    let expected: Vec<_> = EXPECTED_TOKENS
        .iter()
        .copied()
        .filter(|token| *token != NEWLINE && *token != SPACE)
        .collect();
    assert_tokens(&expected, scanner.scan(&mut reader).unwrap());
}
