//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/PathHelper.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::{ExceptionClass, NamespaceException, RepositoryException};

/// Functions for paths, for PHPCR implementations.
///
/// Where PHP gives `false` for an invalid path (`$throw` is `false`), the
/// result is `None` or `false`.
#[derive(Debug)]
pub struct PathHelper;

impl PathHelper {
    /// Whether `path` is a syntactically valid absolute path.
    ///
    /// The JCR specification has few limits on valid paths; an
    /// implementation probably wants its own code, based on this one. A path
    /// that is not normalized is invalid: `/node/.` is `/node` and
    /// `/my/node/..` is `/my`.
    ///
    /// - `destination`: a destination path (of a copy or a move) must not
    ///   end with an index (`[2]`)
    /// - `throw`: an invalid path is an error, not `false`
    /// - `namespace_prefixes`: the known namespace prefixes. When there are
    ///   some, a path with another prefix is invalid.
    ///
    /// # Errors
    ///
    /// `RepositoryException` for an invalid path, `NamespaceException` for
    /// an unknown prefix, both only with `throw`.
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's arguments")]
    pub fn assert_valid_absolute_path(
        path: &str,
        destination: bool,
        throw: bool,
        namespace_prefixes: &[String],
    ) -> Result<bool, Thrown> {
        if !path.starts_with('/')
            || path.contains("//")
            || path.contains("/./")
            || path.contains("/../")
            || (path.len() > 1 && path.ends_with('/'))
        {
            return error(format!("Invalid path '{path}'"), throw);
        }
        if destination && path.ends_with(']') {
            return error(
                format!("Destination path may not end with index: '{path}'"),
                throw,
            );
        }
        if !namespace_prefixes.is_empty() {
            let unknown = unknown_prefixes(path, namespace_prefixes);
            if !unknown.is_empty() {
                if !throw {
                    return Ok(false);
                }
                return Err(NamespaceException::thrown(format!(
                    "Unknown namespace prefix(es) ({}) in path {path}",
                    unknown.join(" and ")
                )));
            }
        }
        Ok(true)
    }

    /// Whether `name` can be the local part of a name (without the
    /// namespace) by the JCR specification.
    ///
    /// The empty string is a valid name: the name of the root node.
    ///
    /// # Errors
    ///
    /// `RepositoryException` for an invalid name, with `throw`.
    pub fn assert_valid_local_name(name: &str, throw: bool) -> Result<bool, Thrown> {
        if matches!(name, "." | "..") {
            return error(
                format!("Name may not be parent or self identifier: {name}"),
                throw,
            );
        }
        if name.contains(['/', ':', '[', ']', '|', '*']) {
            return error(format!("Name contains illegal characters: {name}"), throw);
        }
        Ok(true)
    }

    /// Normalize `path` by JCR's rules (3.4.5), then validate it with
    /// [`assert_valid_absolute_path`](Self::assert_valid_absolute_path).
    ///
    /// Self segments (`.`) go away, and parent segments (`..`) with the
    /// segment before them.
    ///
    /// # Errors
    ///
    /// `RepositoryException` when the path is not a valid absolute path,
    /// with `throw`; `None` without.
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's arguments")]
    pub fn normalize_path(
        path: &str,
        destination: bool,
        throw: bool,
    ) -> Result<Option<String>, Thrown> {
        if path.is_empty() {
            return no_path("Path must not be of zero length".to_owned(), throw);
        }
        if path == "/" {
            return Ok(Some("/".to_owned()));
        }
        if !path.starts_with('/') {
            return no_path(format!("Not an absolute path '{path}'"), throw);
        }

        let mut parts = Vec::new();
        for part in path.split('/') {
            match part {
                "." => {}
                // The first part is the empty name of the root node: "/.."
                // is "/", not "".
                ".." => {
                    if parts.len() > 1 {
                        parts.pop();
                    }
                }
                part => parts.push(part),
            }
        }
        let normalized = if parts.len() > 1 {
            parts.join("/")
        } else {
            "/".to_owned()
        };
        let valid = Self::assert_valid_absolute_path(&normalized, destination, throw, &[])?;
        Ok(valid.then_some(normalized))
    }

    /// As [`normalize_path`](Self::normalize_path), for a path that is
    /// relative to `context` when it is not absolute.
    ///
    /// # Errors
    ///
    /// As `normalize_path()`.
    #[expect(clippy::fn_params_excessive_bools, reason = "upstream's arguments")]
    pub fn absolutize_path(
        path: &str,
        context: &str,
        destination: bool,
        throw: bool,
    ) -> Result<Option<String>, Thrown> {
        if path.is_empty() {
            return no_path("Path must not be of zero length".to_owned(), throw);
        }
        if path.starts_with('/') {
            return Self::normalize_path(path, destination, throw);
        }
        let absolute = if context == "/" {
            format!("/{path}")
        } else {
            format!("{context}/{path}")
        };
        Self::normalize_path(&absolute, destination, throw)
    }

    /// The path relative to `context`: `context + '/' + relative` is `path`.
    /// Both must be normalized.
    ///
    /// # Errors
    ///
    /// `RepositoryException` when `path` is not in `context`, with `throw`;
    /// `None` without.
    pub fn relativize_path(
        path: &str,
        context: &str,
        throw: bool,
    ) -> Result<Option<String>, Thrown> {
        path.strip_prefix(context).map_or_else(
            || no_path(format!("{path} is not within {context}"), throw),
            |relative| Ok(Some(relative.trim_start_matches('/').to_owned())),
        )
    }

    /// The path of the parent of a valid absolute path.
    ///
    /// # Errors
    ///
    /// PHP's `TypeError` for a path without a `/`.
    pub fn get_parent_path(path: &str) -> Result<String, Thrown> {
        match path.rfind('/') {
            Some(0) => Ok("/".to_owned()),
            Some(position) => Ok(path[..position].to_owned()),
            None => Err(Thrown::new(
                "TypeError",
                "substr(): Argument #3 ($length) must be of type ?int, false given",
                0,
            )),
        }
    }

    /// The name of the node at a valid absolute path, with the namespace
    /// prefix: what is after the last `/`.
    ///
    /// # Errors
    ///
    /// `RepositoryException` when the path has no `/`.
    pub fn get_node_name(path: &str) -> Result<String, Thrown> {
        path.rfind('/')
            .map(|position| path[position + 1..].to_owned())
            .ok_or_else(|| {
                RepositoryException::thrown(format!("Path \"{path}\" must be an absolute path"))
            })
    }

    /// The name of the node at a valid absolute path, without the namespace
    /// prefix.
    ///
    /// # Errors
    ///
    /// As [`get_node_name`](Self::get_node_name).
    pub fn get_local_node_name(path: &str) -> Result<String, Thrown> {
        let name = Self::get_node_name(path)?;
        Ok(match name.split_once(':') {
            Some((_, local_name)) => local_name.to_owned(),
            None => name,
        })
    }

    /// The depth of a valid absolute path. The root node is at depth 0; `/`
    /// at the end does not count.
    pub fn get_path_depth(path: &str) -> usize {
        path.trim_end_matches('/').matches('/').count()
    }
}

/// The namespace prefixes in `path` that are not in `known`, each once.
fn unknown_prefixes<'a>(path: &'a str, known: &[String]) -> Vec<&'a str> {
    let mut unknown = Vec::new();
    for segment in path.split('/').skip(1) {
        if let Some((prefix, _)) = segment.split_once(':')
            && !prefix.is_empty()
            && !known.iter().any(|name| name == prefix)
            && !unknown.contains(&prefix)
        {
            unknown.push(prefix);
        }
    }
    unknown
}

fn error(message: String, throw: bool) -> Result<bool, Thrown> {
    if throw {
        Err(RepositoryException::thrown(message))
    } else {
        Ok(false)
    }
}

fn no_path(message: String, throw: bool) -> Result<Option<String>, Thrown> {
    error(message, throw).map(|_| None)
}
