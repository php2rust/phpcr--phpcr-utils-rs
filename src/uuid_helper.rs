//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/UUIDHelper.php

use uuid::Uuid;

/// Functions for universally unique identifiers (UUID).
#[derive(Debug)]
pub struct UUIDHelper;

impl UUIDHelper {
    /// Whether the text can be a UUID: hexadecimal digits in groups of 8, 4,
    /// 4, 4 and 12. As in PHP, one newline can be at the end.
    pub fn is_uuid(id: &str) -> bool {
        let id = id.strip_suffix('\n').unwrap_or(id);
        let mut groups = id.split('-');
        [8, 4, 4, 4, 12].iter().all(|&length| {
            groups.next().is_some_and(|group| {
                group.len() == length && group.bytes().all(|byte| byte.is_ascii_hexdigit())
            })
        }) && groups.next().is_none()
    }

    /// A random UUID (version 4).
    ///
    /// The repository implementation must make sure that the UUID is unique
    /// in the repository.
    pub fn generate_uuid() -> String {
        Uuid::new_v4().to_string()
    }
}
