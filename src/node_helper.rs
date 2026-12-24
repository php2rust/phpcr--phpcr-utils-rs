//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/NodeHelper.php

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use php2rs_compatibility_tools::value::filter::{FILTER_VALIDATE_URL, filter_var};
use php2rs_compatibility_tools::value::random::mt_rand;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::{
    ExceptionClass, ItemInterface, ItemNotFoundException, NamespaceException, NodeInterface,
    RepositoryException, SessionInterface,
};

/// Functions to work with PHPCR nodes.
#[derive(Debug)]
pub struct NodeHelper;

impl NodeHelper {
    /// Create a node and its parents where they do not exist, as `mkdir -p`.
    ///
    /// The result is the last node of `path`.
    ///
    /// # Errors
    ///
    /// The errors of `has_node()`, `get_node()` and `add_node()`.
    pub fn create_path(
        session: &dyn SessionInterface,
        path: &str,
    ) -> Result<Arc<dyn NodeInterface>, Thrown> {
        let mut current = session.get_root_node()?;
        for segment in path.split('/').filter(|segment| !segment.is_empty()) {
            current = if current.has_node(segment)? {
                current.get_node(segment)?
            } else {
                current.add_node(segment, None)?
            };
        }
        Ok(current)
    }

    /// Delete all content of the workspace of the session.
    ///
    /// Save the session after this call. The system items of the root node
    /// stay (see [`is_system_item`](Self::is_system_item)): an
    /// implementation does not let you remove them.
    ///
    /// # Errors
    ///
    /// The errors of the session and of `remove()`.
    pub fn purge_workspace(session: &dyn SessionInterface) -> Result<(), Thrown> {
        let root = session.get_root_node()?;
        for entry in root.get_properties(None)? {
            let (_, property) = entry?;
            if !Self::is_system_item(&*property)? {
                property.remove()?;
            }
        }
        for entry in root.get_nodes(None, None)? {
            let (_, node) = entry?;
            if !Self::is_system_item(&*node)? {
                node.remove()?;
            }
        }
        Ok(())
    }

    /// Whether the item is a system item: you usually want to hide it, and
    /// must not remove it when you purge the repository.
    ///
    /// # Errors
    ///
    /// The errors of `get_depth()` and `get_name()`.
    pub fn is_system_item(item: &dyn ItemInterface) -> Result<bool, Thrown> {
        if item.get_depth()? > 1 {
            return Ok(false);
        }
        let name = item.get_name()?;
        Ok(name.starts_with("jcr:") || name.starts_with("rep:"))
    }

    /// Help to implement `NodeInterface::add_node_auto_named()`: a name that
    /// is not in `used_names`.
    ///
    /// - `used_names`: the names of the child nodes
    /// - `namespaces`: prefix and URI of each known namespace
    /// - `default_namespace`: the prefix when there is no hint
    /// - `name_hint`: the hint, as `add_node_auto_named()` specifies it
    ///
    /// # Errors
    ///
    /// `NamespaceException` when the hint names a namespace that does not
    /// exist, `RepositoryException` for another invalid hint.
    pub fn generate_auto_node_name(
        used_names: &[String],
        namespaces: &[(String, String)],
        default_namespace: &str,
        name_hint: Option<&str>,
    ) -> Result<String, Thrown> {
        let used: HashSet<&str> = used_names.iter().map(String::as_str).collect();
        // No hint: the repository makes the name.
        let Some(hint) = name_hint else {
            return Ok(generate(&used, &format!("{default_namespace}:"), ""));
        };
        // "", ":" or "{}": the empty namespace.
        if matches!(hint, "" | ":" | "{}") {
            return Ok(generate(&used, "", ""));
        }

        let invalid_namespace = || NamespaceException::thrown(format!("Invalid nameHint '{hint}'"));
        let is_prefix = |prefix: &str| namespaces.iter().any(|(known, _)| known == prefix);
        // PHP reads the prefixes "" and "0" as not found.
        let prefix_of = |uri: &str| {
            namespaces
                .iter()
                .find(|(_, known)| known == uri)
                .map(|(prefix, _)| prefix.as_str())
                .filter(|prefix| !matches!(*prefix, "" | "0"))
                .ok_or_else(invalid_namespace)
        };

        // "prefix:"
        if let Some(prefix) = hint.strip_suffix(':')
            && is_identifier(prefix)
        {
            if !is_prefix(prefix) {
                return Err(invalid_namespace());
            }
            return Ok(generate(&used, hint, ""));
        }
        // "{uri}"
        if let Some(uri) = hint
            .strip_prefix('{')
            .and_then(|rest| rest.strip_suffix('}'))
            && is_url(uri)
        {
            return Ok(generate(&used, &format!("{}:", prefix_of(uri)?), ""));
        }
        // "prefix:localNameHint". `$` in PHP's patterns is also before a
        // newline at the end.
        if let Some((prefix, name)) = hint.split_once(':')
            && !name.contains(':')
            && is_identifier(prefix.strip_suffix('\n').unwrap_or(prefix))
            && is_identifier(name.strip_suffix('\n').unwrap_or(name))
        {
            if !is_prefix(prefix) {
                return Err(invalid_namespace());
            }
            return Ok(generate(&used, &format!("{prefix}:"), name));
        }
        // "{uri}localNameHint"
        if let Some((uri, name)) = hint.strip_prefix('{').and_then(|rest| rest.split_once('}'))
            && !uri.is_empty()
            && let name = name.strip_suffix('\n').unwrap_or(name)
            && is_identifier(name)
        {
            return Ok(generate(&used, &format!("{}:", prefix_of(uri)?), name));
        }

        Err(RepositoryException::thrown(format!(
            "Invalid nameHint '{hint}'"
        )))
    }

    /// The moves that make the order `new` from the order `old`, when they
    /// are done one after the other.
    ///
    /// Each move is an element and the element that it must be before;
    /// `None` is the end of the list. Elements of `old` that are not in
    /// `new` do not count.
    ///
    /// # Errors
    ///
    /// `ItemNotFoundException` when `new` has an element that is not in
    /// `old`.
    pub fn calculate_order_before(
        old: &[String],
        new: &[String],
    ) -> Result<Vec<(String, Option<String>)>, Thrown> {
        let kept: HashSet<&str> = new.iter().map(String::as_str).collect();
        let mut order = Order::new(
            old.iter()
                .filter(|name| kept.contains(name.as_str()))
                .cloned()
                .collect(),
        );
        let mut moves: Vec<(String, Option<String>)> = Vec::new();
        let mut add = |name: &str, destination: Option<&str>| {
            let destination = destination.map(str::to_owned);
            match moves.iter_mut().find(|(moved, _)| moved == name) {
                Some(entry) => entry.1 = destination,
                None => moves.push((name.to_owned(), destination)),
            }
        };

        // Backwards through the new order.
        for (position, current) in new.iter().enumerate().rev() {
            let index = order.index.get(current).copied();
            if let Some(next) = new.get(position + 1) {
                // Move it when the two are not neighbours.
                if Some(index.map_or(1, |index| index + 1)) != order.index.get(next).copied() {
                    add(current, Some(next));
                    order = order.moved(current, Some(next))?;
                }
            } else if index != Some(position) {
                add(current, None);
                order = order.moved(current, None)?;
            }
        }
        Ok(moves)
    }

    /// Move the element `name` of `list` to the place before `destination`,
    /// or to the end.
    ///
    /// # Errors
    ///
    /// `ItemNotFoundException` when an element is not in the list.
    pub fn order_before_array(
        name: &str,
        destination: Option<&str>,
        list: &[String],
    ) -> Result<Vec<String>, Thrown> {
        Order::new(list.to_vec())
            .moved(name, destination)
            .map(|order| order.names)
    }
}

/// A list of names, and the key that each name has in PHP's array. A move to
/// the end leaves a hole in the keys, and so gives a move that is not
/// necessary, but does no harm.
struct Order {
    names: Vec<String>,
    index: HashMap<String, usize>,
}

impl Order {
    fn new(names: Vec<String>) -> Self {
        let index = names.iter().cloned().zip(0..).collect();
        Self { names, index }
    }

    fn moved(self, name: &str, destination: Option<&str>) -> Result<Self, Thrown> {
        let mut names = self.names;
        let position = |names: &[String], name: &str| {
            names.iter().position(|known| known == name).ok_or_else(|| {
                ItemNotFoundException::thrown(format!("{name} is not a child of this node"))
            })
        };
        let old = position(&names, name)?;
        let Some(destination) = destination else {
            let moved = names.remove(old);
            names.push(moved);
            let index = names
                .iter()
                .cloned()
                .zip((0..).filter(|&key| key != old))
                .collect();
            return Ok(Self { names, index });
        };
        let mut new = position(&names, destination)?;
        if old < new {
            new -= 1;
        }
        let moved = names.remove(old);
        names.insert(new, moved);
        Ok(Self::new(names))
    }
}

/// A name with a random number at the end that is not in use.
fn generate(used: &HashSet<&str>, prefix: &str, name_part: &str) -> String {
    loop {
        let name = format!("{prefix}{name_part}{}", mt_rand());
        if !used.contains(name.as_str()) {
            return name;
        }
    }
}

/// `/^[a-zA-Z][a-zA-Z0-9]*$/`, without the newline that `$` accepts.
fn is_identifier(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// `filter_var($text, FILTER_VALIDATE_URL)`. `filter_var()` refuses to
/// answer for schemes other than `http`: PHP accepts these with a host.
fn is_url(text: &str) -> bool {
    filter_var(&Value::from(text), FILTER_VALIDATE_URL, &Value::Null)
        .map_or_else(|_| text.contains("://"), |value| value.is_truthy())
}
