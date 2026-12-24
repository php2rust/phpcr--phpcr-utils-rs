//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/TraversingItemVisitor.php

use std::collections::VecDeque;
use std::{fmt, mem};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::{ExceptionClass, Item, ItemVisitorInterface, RepositoryException};

use crate::TreeWalkerVisitor;

/// What a subclass of PHP's `TraversingItemVisitor` does with the items.
pub trait TraversingItemVisitorHooks: fmt::Debug {
    /// Called when the visitor comes to an item, before its descendants.
    ///
    /// `depth` is the depth of the item. `state` is what PHP's class keeps
    /// in protected properties.
    ///
    /// # Errors
    ///
    /// Any error stops the walk.
    fn entering(&mut self, state: &mut Traversal, item: &Item, depth: i64) -> Result<(), Thrown>;

    /// Called when the visitor leaves an item, after its descendants.
    ///
    /// # Errors
    ///
    /// Any error stops the walk.
    fn leaving(&mut self, state: &mut Traversal, item: &Item, depth: i64) -> Result<(), Thrown>;
}

/// Where a [`TraversingItemVisitor`] is.
#[derive(Debug, Default)]
pub struct Traversal {
    /// Whether the traversal is breadth-first; the default is depth-first.
    pub breadth_first: bool,
    /// The largest depth from the first item; no limit for -1. For 0, only
    /// the first item is visited.
    pub max_depth: i64,
    /// The items of the current level, for breadth-first traversal.
    pub current_queue: VecDeque<Item>,
    /// The items of the next level, for breadth-first traversal.
    pub next_queue: VecDeque<Item>,
    /// The depth of the current item.
    pub current_depth: i64,
}

/// A visitor that goes through an item and its descendants, depth-first or
/// breadth-first, to a maximum depth.
///
/// PHP's class is abstract. Here [`TraversingItemVisitorHooks`] has the two
/// methods that a subclass adds.
///
/// Upstream never fills the queues of the breadth-first mode: without a hook
/// that fills [`Traversal::next_queue`], this mode visits each node before
/// its child nodes.
#[derive(Debug)]
pub struct TraversingItemVisitor<H> {
    state: Traversal,
    hooks: H,
}

impl<H: TraversingItemVisitorHooks> TraversingItemVisitor<H> {
    /// See [`Traversal`] for `breadth_first` and `max_depth`.
    pub fn new(hooks: H, breadth_first: bool, max_depth: i64) -> Self {
        Self {
            state: Traversal {
                breadth_first,
                max_depth,
                ..Traversal::default()
            },
            hooks,
        }
    }

    /// The object with the hooks.
    pub const fn hooks(&self) -> &H {
        &self.hooks
    }

    /// The object with the hooks, without the visitor.
    pub fn into_hooks(self) -> H {
        self.hooks
    }

    const fn goes_deeper(&self) -> bool {
        self.state.max_depth == -1 || self.state.current_depth < self.state.max_depth
    }

    fn enter(&mut self, item: &Item) -> Result<(), Thrown> {
        let depth = self.state.current_depth;
        self.hooks.entering(&mut self.state, item, depth)
    }

    fn leave(&mut self, item: &Item) -> Result<(), Thrown> {
        let depth = self.state.current_depth;
        self.hooks.leaving(&mut self.state, item, depth)
    }

    fn visit_children(&mut self, item: &Item) -> Result<(), Thrown> {
        let Item::Node(node) = item else {
            return Ok(());
        };
        for entry in node.get_properties(None)? {
            let (_, property) = entry?;
            property.accept(self)?;
        }
        for entry in node.get_nodes(None, None)? {
            let (_, child) = entry?;
            child.accept(self)?;
        }
        Ok(())
    }

    fn visit_node(&mut self, item: &Item) -> Result<(), Thrown> {
        self.enter(item)?;
        if !self.state.breadth_first {
            if self.goes_deeper() {
                self.state.current_depth += 1;
                self.visit_children(item)?;
                self.state.current_depth -= 1;
            }
            return self.leave(item);
        }

        self.leave(item)?;
        if self.goes_deeper() {
            self.visit_children(item)?;
        }
        while !self.state.current_queue.is_empty() || !self.state.next_queue.is_empty() {
            if self.state.current_queue.is_empty() {
                self.state.current_depth += 1;
                self.state.current_queue = mem::take(&mut self.state.next_queue);
            }
            match self.state.current_queue.pop_front() {
                Some(Item::Node(node)) => node.accept(self)?,
                Some(Item::Property(property)) => property.accept(self)?,
                None => {}
            }
        }
        self.state.current_depth = 0;
        Ok(())
    }
}

impl<H: TraversingItemVisitorHooks> ItemVisitorInterface for TraversingItemVisitor<H> {
    fn visit(&mut self, item: &Item) -> Result<(), Thrown> {
        if self.state.current_depth == 0 {
            self.state.current_depth = match item {
                Item::Node(node) => node.get_depth()?,
                Item::Property(property) => property.get_depth()?,
            };
        }
        match item {
            Item::Property(_) => {
                self.enter(item)?;
                self.leave(item)
            }
            Item::Node(_) => self.visit_node(item).inspect_err(|error| {
                if RepositoryException::is_class_of(error) {
                    self.state.current_depth = 0;
                }
            }),
        }
    }
}

impl<H: TraversingItemVisitorHooks> TreeWalkerVisitor for TraversingItemVisitor<H> {
    fn set_level(&mut self, level: i64) {
        self.state.current_depth = level;
    }
}
