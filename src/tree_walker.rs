//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/TreeWalker.php

#![expect(
    clippy::disallowed_types,
    reason = "one filter can be in the list for nodes and in the list for properties"
)]

use std::ptr;
use std::rc::Rc;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::{ItemInterface, ItemVisitorInterface, NodeInterface};

use crate::TreeWalkerFilterInterface;

/// A visitor for a [`TreeWalker`].
///
/// The walker of PHP looks whether the visitor has these methods; a visitor
/// that does not have one keeps the empty method.
pub trait TreeWalkerVisitor: ItemVisitorInterface {
    /// The depth of the next item, from the node where the walk starts.
    fn set_level(&mut self, _level: i64) {}

    /// Whether to show the full path of the next node, not only its name.
    fn set_show_full_path(&mut self, _show_full_path: bool) {}
}

/// Walks through a node, its properties and its descendants, and gives them
/// to the visitors.
///
/// The visitors live as long as `'a`, and can write to something that the
/// caller owns.
#[derive(Debug)]
pub struct TreeWalker<'a> {
    node_visitor: Box<dyn TreeWalkerVisitor + 'a>,
    property_visitor: Option<Box<dyn TreeWalkerVisitor + 'a>>,
    node_filters: Vec<Rc<dyn TreeWalkerFilterInterface + 'a>>,
    property_filters: Vec<Rc<dyn TreeWalkerFilterInterface + 'a>>,
}

impl<'a> TreeWalker<'a> {
    /// A walker with a visitor for nodes and, where the properties are of
    /// interest, a visitor for properties.
    pub fn new(
        node_visitor: Box<dyn TreeWalkerVisitor + 'a>,
        property_visitor: Option<Box<dyn TreeWalkerVisitor + 'a>>,
    ) -> Self {
        Self {
            node_visitor,
            property_visitor,
            node_filters: Vec::new(),
            property_filters: Vec::new(),
        }
    }

    /// The visitor for the properties.
    pub fn property_visitor(&self) -> Option<&(dyn TreeWalkerVisitor + 'a)> {
        self.property_visitor.as_deref()
    }

    /// Visit only the nodes that the filter permits. A node that is not
    /// visited hides its descendants.
    pub fn add_node_filter(&mut self, filter: Rc<dyn TreeWalkerFilterInterface + 'a>) {
        add_filter(&mut self.node_filters, filter);
    }

    /// Visit only the properties that the filter permits.
    pub fn add_property_filter(&mut self, filter: Rc<dyn TreeWalkerFilterInterface + 'a>) {
        add_filter(&mut self.property_filters, filter);
    }

    /// Visit `node`, then its properties, then its child nodes.
    ///
    /// - `recurse`: the largest depth, from `node`; no limit when negative
    /// - `level`: the depth of `node`
    ///
    /// # Errors
    ///
    /// The errors of the visitors, the filters and the nodes.
    pub fn traverse(
        &mut self,
        node: &Arc<dyn NodeInterface>,
        recurse: i64,
        level: i64,
    ) -> Result<(), Thrown> {
        if !must_visit(&self.node_filters, &**node)? {
            return Ok(());
        }
        self.node_visitor.set_level(level);
        self.node_visitor.set_show_full_path(level == 0);
        node.accept(&mut *self.node_visitor)?;

        if let Some(visitor) = &mut self.property_visitor {
            for entry in node.get_properties(None)? {
                let (_, property) = entry?;
                if must_visit(&self.property_filters, &*property)? {
                    visitor.set_level(level);
                    property.accept(&mut **visitor)?;
                }
            }
        }

        for entry in node.get_nodes(None, None)? {
            let (_, child) = entry?;
            if recurse < 0 || level < recurse {
                self.traverse(&child, recurse, level + 1)?;
            }
        }
        Ok(())
    }
}

/// Add the filter when the list does not have the same object.
fn add_filter<'a>(
    filters: &mut Vec<Rc<dyn TreeWalkerFilterInterface + 'a>>,
    filter: Rc<dyn TreeWalkerFilterInterface + 'a>,
) {
    if !filters
        .iter()
        .any(|known| ptr::addr_eq(Rc::as_ptr(known), Rc::as_ptr(&filter)))
    {
        filters.push(filter);
    }
}

fn must_visit(
    filters: &[Rc<dyn TreeWalkerFilterInterface + '_>],
    item: &dyn ItemInterface,
) -> Result<bool, Thrown> {
    for filter in filters {
        if !filter.must_visit(item)? {
            return Ok(false);
        }
    }
    Ok(true)
}
