//! Port of tests/PHPCR/Tests/Util/PathHelperTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/PathHelperTest.php

use php2rs_phpcr_phpcr::{NamespaceException, RepositoryException};
use php2rs_phpcr_phpcr_utils::PathHelper;

use crate::support::{strings, throws};

// assertValidPath tests

#[test]
fn testAssertValidAbsolutePath() {
    for (path, destination) in [
        ("/parent/child", false),
        ("/", false),
        ("/jcr:foo_/b-a/0^.txt", false),
        ("/parent[7]/child", false),
        // index is allowed in destination parent path, only not in last element
        ("/parent[7]/child", true),
        ("/parent[7]/child[3]", false),
    ] {
        assert!(
            PathHelper::assert_valid_absolute_path(path, destination, true, &[]).unwrap(),
            "{path}"
        );
    }
}

/// `dataproviderInvalidAbsolutePaths()`.
const INVALID_ABSOLUTE_PATHS: [(&str, bool); 7] = [
    ("/parent/child[7]", true), // destination last element with index
    ("parent", false),          // not absolute
    ("/parent//child", false),
    ("//", false),
    ("/parent/../child", false),
    ("/parent/./child", false),
    ("/parent/child/", false),
];

#[test]
fn testAssertInvalidAbsolutePath() {
    for (path, destination) in INVALID_ABSOLUTE_PATHS {
        throws::<RepositoryException>(PathHelper::assert_valid_absolute_path(
            path,
            destination,
            true,
            &[],
        ));
    }
}

#[test]
fn testAssertAbsolutePathNamespace() {
    for path in [
        "/parent/child",
        "/jcr:localname",
        "/jcr:localname/test",
        "/jcr:localname/test/nt:node",
        "/jcr:localname/test/nt:node/bla",
        "/",
        "/jcr:foo_/b-a/0^.txt",
        "/parent[7]/child",
        "/jcr:localname[3]/test",
    ] {
        assert!(
            PathHelper::assert_valid_absolute_path(path, false, true, &strings(&["jcr", "nt"]))
                .unwrap(),
            "{path}"
        );
    }
}

#[test]
fn testAssertInvalidNamespaceAbsolutePath() {
    let thrown = throws::<NamespaceException>(PathHelper::assert_valid_absolute_path(
        "/invalidprefix:localname/other-ns:test/invalidprefix:node/bla",
        false,
        true,
        &strings(&["jcr", "nt"]),
    ));
    assert!(
        thrown
            .message
            .to_string_lossy()
            .contains("invalidprefix and other-ns"),
        "{thrown:?}"
    );
}

#[test]
fn testAssertInvalidAbsolutePathNoThrow() {
    for (path, destination) in INVALID_ABSOLUTE_PATHS {
        assert!(
            !PathHelper::assert_valid_absolute_path(path, destination, false, &[]).unwrap(),
            "{path}"
        );
    }
}

// assertValidLocalName tests

#[test]
fn testAssertValidLocalName() {
    assert!(PathHelper::assert_valid_local_name("nodename", true).unwrap());
}

#[test]
fn testAssertValidLocalNameRootnode() {
    assert!(PathHelper::assert_valid_local_name("", true).unwrap());
}

#[test]
fn testAssertInvalidLocalName() {
    for name in ["jcr:nodename", "/path", ".", ".."] {
        throws::<RepositoryException>(PathHelper::assert_valid_local_name(name, true));
    }
}

// normalizePath tests

#[test]
fn testNormalizePath() {
    for (input, output) in [
        ("/", "/"),
        ("/../foo", "/foo"),
        ("/../", "/"),
        ("/foo/../bar", "/bar"),
        ("/foo/./bar", "/foo/bar"),
    ] {
        assert_eq!(
            PathHelper::normalize_path(input, false, true)
                .unwrap()
                .as_deref(),
            Some(output),
            "{input}"
        );
    }
}

/// `dataproviderNormalizePathInvalid()`.
const NORMALIZE_PATH_INVALID: [&str; 5] = ["foo/bar", "bar", "/foo/bar/", "", "//"];

#[test]
fn testNormalizePathInvalidThrow() {
    for input in NORMALIZE_PATH_INVALID {
        throws::<RepositoryException>(PathHelper::normalize_path(input, false, true));
    }
}

#[test]
fn testNormalizePathInvalidNoThrow() {
    for input in NORMALIZE_PATH_INVALID {
        assert_eq!(
            PathHelper::normalize_path(input, true, false).unwrap(),
            None,
            "{input}"
        );
    }
}

// absolutizePath tests

#[test]
fn testAbsolutizePath() {
    for (input, context, output) in [
        ("/../foo", "/", "/foo"),
        ("../", "/", "/"),
        ("../foo/bar", "/baz", "/foo/bar"),
        ("foo/./bar", "/baz", "/baz/foo/bar"),
    ] {
        assert_eq!(
            PathHelper::absolutize_path(input, context, false, true)
                .unwrap()
                .as_deref(),
            Some(output),
            "{input}"
        );
    }
}

/// `dataproviderAbsolutizePathInvalid()`.
const ABSOLUTIZE_PATH_INVALID: [(&str, &str, bool); 4] = [
    ("", "/context", false),
    ("//", "/context", false),
    ("foo", "//", false),
    ("foo[2]", "/bar", true),
];

#[test]
fn testAbsolutizePathInvalidThrow() {
    for (input, context, target) in ABSOLUTIZE_PATH_INVALID {
        throws::<RepositoryException>(PathHelper::absolutize_path(input, context, target, true));
    }
}

#[test]
fn testAbsolutizePathInvalidNoThrow() {
    for (input, context, target) in ABSOLUTIZE_PATH_INVALID {
        assert_eq!(
            PathHelper::absolutize_path(input, context, target, false).unwrap(),
            None,
            "{input}"
        );
    }
}

// relativizePath tests

#[test]
fn testRelativizePath() {
    for (input, context, output) in [
        ("/parent/path/child", "/parent", "path/child"),
        ("/child", "/", "child"),
    ] {
        assert_eq!(
            PathHelper::relativize_path(input, context, true)
                .unwrap()
                .as_deref(),
            Some(output),
            "{input}"
        );
    }
}

/// `dataproviderRelativizePathInvalid()`.
const RELATIVIZE_PATH_INVALID: [(&str, &str); 2] =
    [("/path", "/context"), ("/parent", "/parent/child")];

#[test]
fn testRelativizePathInvalidThrow() {
    for (input, context) in RELATIVIZE_PATH_INVALID {
        throws::<RepositoryException>(PathHelper::relativize_path(input, context, true));
    }
}

#[test]
fn testRelativizePathInvalidNoThrow() {
    for (input, context) in RELATIVIZE_PATH_INVALID {
        assert_eq!(
            PathHelper::relativize_path(input, context, false).unwrap(),
            None,
            "{input}"
        );
    }
}

// getParentPath tests

#[test]
fn testGetParentPath() {
    for (path, parent) in [
        ("/parent/child", "/parent"),
        ("/jcr:parent/ns:child", "/jcr:parent"),
        ("/child", "/"),
        ("/", "/"),
    ] {
        assert_eq!(PathHelper::get_parent_path(path).unwrap(), parent, "{path}");
    }
}

// getNodeName tests

#[test]
fn testGetNodeName() {
    for (path, expected) in [
        ("/parent/child", "child"),
        ("/parent/ns:child", "ns:child"),
        ("/", ""),
    ] {
        assert_eq!(PathHelper::get_node_name(path).unwrap(), expected, "{path}");
    }
}

#[test]
fn testGetLocalNodeName() {
    for (path, expected) in [
        ("/parent/child", "child"),
        ("/foo:child", "child"),
        ("/parent/ns:child", "child"),
        ("/ns:parent/child:foo", "foo"),
        ("/", ""),
    ] {
        assert_eq!(
            PathHelper::get_local_node_name(path).unwrap(),
            expected,
            "{path}"
        );
    }
}

#[test]
fn testGetNodeNameMustBeAbsolute() {
    let thrown = throws::<RepositoryException>(PathHelper::get_node_name("foobar"));
    assert!(
        thrown
            .message
            .to_string_lossy()
            .contains("must be an absolute path"),
        "{thrown:?}"
    );
}

// getPathDepth tests

#[test]
fn testGetPathDepth() {
    for (path, depth) in [("/", 0), ("/foo", 1), ("/foo/bar", 2), ("/foo/bar/", 2)] {
        assert_eq!(PathHelper::get_path_depth(path), depth, "{path}");
    }
}
