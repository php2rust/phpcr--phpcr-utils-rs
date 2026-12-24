//! Helpers of the tests.
//!
//! Upstream: none

use std::any::type_name;
use std::fmt::Debug;

use php2rs_compatibility_tools::date::DateTimeImmutable;
use php2rs_compatibility_tools::date::object::DateTime;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::ExceptionClass;

/// PHP's list of strings.
pub fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// `expectException(E::class)`: the exception, which must be an `E`.
#[track_caller]
pub fn throws<E: ExceptionClass>(result: Result<impl Debug, Thrown>) -> Thrown {
    let thrown = result.unwrap_err();
    assert!(
        E::is_class_of(&thrown),
        "{} expected, got {thrown:?}",
        type_name::<E>()
    );
    thrown
}

/// `new \DateTime($text)`.
pub fn date(text: &str) -> Value {
    DateTime::object(DateTimeImmutable::new(text, None).unwrap())
}
