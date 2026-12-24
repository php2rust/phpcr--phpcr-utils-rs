//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Exception/ParserException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::exception::register;

use crate::cnd::scanner::{GenericToken, TokenQueue};

/// The CND text does not follow the grammar.
#[derive(Debug)]
pub struct ParserException;

impl ExceptionClass for ParserException {
    const CLASS: &str = "PHPCR\\Util\\CND\\Exception\\ParserException";
    const PARENT: &str = "Exception";
}

impl ParserException {
    /// `new ParserException($queue, $msg)`: the message has the current token
    /// and the next ones. This takes up to five tokens from the queue.
    ///
    /// At the end of the queue the result is PHP's `Error`: upstream's
    /// constructor calls a method on the missing token.
    pub fn at_token(queue: &mut TokenQueue, message: &str) -> Thrown {
        register(Self::CLASS, Self::PARENT);
        let Some(token) = queue.peek(0) else {
            return Thrown::new("Error", "Call to a member function getType() on false", 0);
        };
        let mut text = format!(
            "PARSER ERROR: {message}. Current token is [{}, '",
            GenericToken::get_type_name(token.get_type())
        )
        .into_bytes();
        text.extend(token.get_data().as_bytes());
        text.extend(
            format!(
                "'] at line {}, column {}\nBuffer lookup: \"",
                token.get_line(),
                token.get_row()
            )
            .into_bytes(),
        );
        for _ in 0..5 {
            let Some(token) = queue.get(1) else { break };
            text.extend(token.get_data().as_bytes());
            text.push(b' ');
        }
        text.push(b'"');
        Self::thrown(text)
    }
}
