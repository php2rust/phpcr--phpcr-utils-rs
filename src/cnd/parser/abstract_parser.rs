//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Parser/AbstractParser.php

use php2rs_compatibility_tools::value::Thrown;

use crate::cnd::exception::ParserException;
use crate::cnd::scanner::{GenericToken, Token, TokenQueue};

/// What parsers have in common: a queue of tokens, and tests for the next
/// token.
#[derive(Debug, Default)]
pub struct AbstractParser {
    /// The tokens to parse.
    pub token_queue: TokenQueue,
}

impl AbstractParser {
    /// Whether the next token has this type and, where `data` is not empty,
    /// this data. The token stays in the queue.
    ///
    /// With `ignore_case` this has the error of upstream: data that is
    /// different also without regard to case is accepted, and data that
    /// differs only in case is refused.
    pub fn check_token(&self, r#type: i64, data: Option<&str>, ignore_case: bool) -> bool {
        let Some(token) = self.token_queue.peek(0) else {
            return false;
        };
        if token.get_type() != r#type {
            return false;
        }
        match data {
            None | Some("" | "0") => true,
            Some(data) => {
                let given = token.get_data().as_bytes();
                given == data.as_bytes()
                    || (ignore_case && !given.eq_ignore_ascii_case(data.as_bytes()))
            }
        }
    }

    /// Whether [`check_token`](Self::check_token) is true for one of `data`.
    pub fn check_token_in(&self, r#type: i64, data: &[&str], ignore_case: bool) -> bool {
        data.iter()
            .any(|data| self.check_token(r#type, Some(data), ignore_case))
    }

    /// Take the next token, which must have this type and this data.
    ///
    /// # Errors
    ///
    /// `ParserException` for another token.
    pub fn expect_token(&mut self, r#type: i64, data: Option<&str>) -> Result<Token, Thrown> {
        match self.check_and_expect_token(r#type, data) {
            Some(token) => Ok(token),
            None => Err(ParserException::at_token(
                &mut self.token_queue,
                &format!(
                    "Expected token [{}, '{}']",
                    GenericToken::get_type_name(r#type),
                    data.unwrap_or_default()
                ),
            )),
        }
    }

    /// Take the next token when it has this type and this data.
    pub fn check_and_expect_token(&mut self, r#type: i64, data: Option<&str>) -> Option<Token> {
        if self.check_token(r#type, data, false) {
            self.token_queue.get(1)
        } else {
            None
        }
    }
}
