//! Port of tests/PHPCR/Tests/Util/QOM/Sql2ToQomQueryConverterTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/QOM/Sql2ToQomQueryConverterTest.php

use std::sync::Arc;

use php2rust_phpcr::mocks::MockQueryObjectModelFactory;
use php2rust_phpcr::query::InvalidQueryException;
use php2rust_phpcr_utils::ValueConverter;
use php2rust_phpcr_utils::qom::Sql2ToQomQueryConverter;

use crate::support::throws;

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
