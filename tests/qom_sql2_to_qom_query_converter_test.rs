//! Port of tests/PHPCR/Tests/Util/QOM/Sql2ToQomQueryConverterTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/QOM/Sql2ToQomQueryConverterTest.php

use std::sync::Arc;

use php2rs_phpcr_phpcr::mocks::MockQueryObjectModelFactory;
use php2rs_phpcr_phpcr::query::InvalidQueryException;
use php2rs_phpcr_phpcr_utils::ValueConverter;
use php2rs_phpcr_phpcr_utils::qom::Sql2ToQomQueryConverter;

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
