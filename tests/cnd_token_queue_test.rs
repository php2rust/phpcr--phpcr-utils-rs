//! Port of tests/PHPCR/Tests/Util/CND/Scanner/TokenQueueTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/CND/Scanner/TokenQueueTest.php

use php2rs_phpcr_phpcr_utils::cnd::scanner::{Token, TokenQueue};

fn token(n: i64) -> Token {
    Token::new(n, format!("token {n}"))
}

/// `setUp()`.
fn queue() -> TokenQueue {
    let mut queue = TokenQueue::default();
    for n in 0..4 {
        queue.add(token(n));
    }
    queue
}

fn tokens(queue: &TokenQueue) -> Vec<Token> {
    queue.iter().cloned().collect()
}

#[test]
fn testAdd() {
    let mut queue = TokenQueue::default();
    assert_eq!(tokens(&queue), []);

    queue.add(token(0));
    assert_eq!(tokens(&queue), [token(0)]);

    queue.add(token(1));
    assert_eq!(tokens(&queue), [token(0), token(1)]);
}

#[test]
fn testResetAndPeek() {
    let mut queue = queue();
    assert_eq!(queue.reset(), Some(&token(0)));
    assert_eq!(queue.peek(0), Some(&token(0)));
}

#[test]
fn testIsEofAndNext() {
    let mut queue = queue();
    // Token0
    assert!(!queue.is_eof());
    // Token1
    queue.next();
    assert!(!queue.is_eof());
    // Token2
    queue.next();
    assert!(!queue.is_eof());
    // Token3
    queue.next();
    assert!(!queue.is_eof());
    // EOF
    queue.next();
    assert!(queue.is_eof());
}

#[test]
fn testIsEofEmptyQueue() {
    let mut queue = TokenQueue::default();
    assert!(queue.is_eof());
    queue.add(Token::new(0, "token"));
    assert!(!queue.is_eof());
}

#[test]
fn testGet() {
    let mut queue = queue();
    queue.reset();
    for n in 0..4 {
        assert_eq!(queue.get(1), Some(token(n)));
    }
    assert_eq!(queue.get(1), None);
}

#[test]
fn testGetIterator() {
    assert_eq!(tokens(&queue()), [token(0), token(1), token(2), token(3)]);
}
