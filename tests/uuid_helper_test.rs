//! Port of tests/PHPCR/Tests/Util/UUIDHelperTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/UUIDHelperTest.php

use php2rs_phpcr_phpcr_utils::UUIDHelper;

#[test]
fn testGenerateUUID() {
    let id = UUIDHelper::generate_uuid();
    let lengths: Vec<usize> = id.split('-').map(str::len).collect();
    assert_eq!(lengths, [8, 4, 4, 4, 12], "{id}");
    assert!(
        id.bytes().all(|b| b == b'-' || b.is_ascii_hexdigit()),
        "{id}"
    );
}

#[test]
fn testIsUUID() {
    assert!(UUIDHelper::is_uuid("550e8400-e29b-41d4-a716-446655440000"));
    assert!(UUIDHelper::is_uuid("00000000-0000-0000-C000-000000000046"));
    assert!(!UUIDHelper::is_uuid("not a uuid"));
    assert!(!UUIDHelper::is_uuid("123456"));
}
