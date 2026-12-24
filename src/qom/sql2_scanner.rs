//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/Sql2Scanner.php

use std::mem;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::query::InvalidQueryException;

/// Divides an SQL2 query into tokens.
#[derive(Debug, Clone)]
pub struct Sql2Scanner {
    sql2: String,
    tokens: Vec<String>,
    position: usize,
}

impl Sql2Scanner {
    /// A scanner at the first token of `sql2`.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for a string without an end, and for quotes
    /// that are not in pairs. Also for a `[` without a `]`, where upstream
    /// never stops, but not if this `[` is the first character.
    pub fn new(sql2: &str) -> Result<Self, Thrown> {
        Ok(Self {
            sql2: sql2.to_owned(),
            tokens: scan(sql2)?,
            position: 0,
        })
    }

    /// The token at `offset` from the position, without a move. It is empty
    /// after the last token.
    pub fn lookup_next_token(&self, offset: usize) -> &str {
        self.tokens
            .get(self.position + offset)
            .map_or("", |token| trim(token))
    }

    /// Take the next token. It is empty after the last token.
    pub fn fetch_next_token(&mut self) -> String {
        let token = self.lookup_next_token(0).to_owned();
        if !token.is_empty() {
            self.position += 1;
        }
        token
    }

    /// Take the next token, which must be `token`.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for another token.
    pub fn expect_token(&mut self, token: &str, case_insensitive: bool) -> Result<(), Thrown> {
        let next = self.fetch_next_token();
        if self.token_is(&next, token, case_insensitive) {
            return Ok(());
        }
        Err(InvalidQueryException::thrown(format!(
            "Syntax error: Expected '{token}', found '{next}' in {}",
            self.sql2
        )))
    }

    /// Take the next tokens, which must be `tokens`.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for another token.
    pub fn expect_tokens(&mut self, tokens: &[&str], case_insensitive: bool) -> Result<(), Thrown> {
        tokens
            .iter()
            .try_for_each(|token| self.expect_token(token, case_insensitive))
    }

    /// Whether the two are the same token.
    #[expect(clippy::unused_self, reason = "a method in PHP")]
    pub fn token_is(&self, token: &str, value: &str, case_insensitive: bool) -> bool {
        if case_insensitive {
            token.eq_ignore_ascii_case(value)
        } else {
            token == value
        }
    }
}

/// PHP's `trim()`.
fn trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\u{b}'])
}

fn scan(sql2: &str) -> Result<Vec<String>, Thrown> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut is_escaped = false;
    let mut escaped_quotes = 0_usize;
    let mut characters = sql2.char_indices().peekable();

    while let Some((index, character)) = characters.next() {
        if quote.is_none() && matches!(character, ' ' | '\t' | '\n' | '\r') {
            if !current.is_empty() {
                tokens.push(mem::take(&mut current));
            }
            continue;
        }
        if quote.is_none() && matches!(character, '.' | ',' | '(' | ')' | '=') {
            if !current.is_empty() {
                tokens.push(mem::take(&mut current));
            }
            tokens.push(character.to_string());
            continue;
        }

        // A name in brackets.
        if !is_escaped && character == '[' {
            // Upstream keeps the text before the bracket: it is also the
            // start of the token after the bracket.
            if !current.is_empty() {
                tokens.push(current.clone());
            }
            let Some((content, _)) = sql2[index + 1..].split_once(']') else {
                if index > 0 {
                    return Err(InvalidQueryException::thrown(format!(
                        "Syntax error: unterminated bracket in '{sql2}'"
                    )));
                }
                // Upstream takes all but the last character as the name, and
                // then goes on after the bracket.
                let mut content = sql2[1..].chars();
                content.next_back();
                tokens.push(format!("[{}]", content.as_str().trim_matches('"')));
                continue;
            };
            tokens.push(format!("[{}]", content.trim_matches('"')));
            let end = index + 1 + content.len();
            while characters.next_if(|&(next, _)| next <= end).is_some() {}
            continue;
        }

        current.push(character);
        if !is_escaped && matches!(character, '"' | '\'') {
            // Two single quotes are one escaped quote. This does not count
            // whether the quotes are in pairs.
            if character == '\'' && matches!(characters.peek(), Some((_, '\''))) {
                is_escaped = true;
                escaped_quotes += 1;
                continue;
            }
            if escaped_quotes % 2 == 1 && quote != Some('\'') {
                return Err(InvalidQueryException::thrown(format!(
                    "Syntax error: Number of single quotes to be even: {current}"
                )));
            }
            if quote == Some(character) {
                quote = None;
                tokens.push(mem::take(&mut current));
            } else if quote.is_none() {
                quote = Some(character);
                // `AS"abc"`: AS is a token.
                if current.len() > 1 {
                    current.pop();
                    tokens.push(mem::replace(&mut current, character.to_string()));
                }
            }
        }
        is_escaped = character == '\\';
    }

    if quote.is_some() {
        return Err(InvalidQueryException::thrown(format!(
            "Syntax error: unterminated quoted string {current} in '{sql2}'"
        )));
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    Ok(tokens)
}
