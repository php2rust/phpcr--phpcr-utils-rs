//! Port of phpcr/phpcr-utils 2.0.3: helpers for implementations and users of
//! the PHP Content Repository.
//!
//! - [`PathHelper`], [`NodeHelper`], [`UUIDHelper`], [`ValueConverter`]
//! - [`TreeWalker`] and [`TraversingItemVisitor`], to go through a tree of
//!   nodes
//! - [`cnd`]: node type definitions in the JCR 2.0 notation
//! - [`qom`]: SQL and SQL2 queries from and to the query object model, and a
//!   query builder
//! - `console` (with the feature of that name): the commands and helpers for
//!   symfony/console
//!
//! See `docs/port.md` for what differs from PHP.
//!
//! PHPCR Utils source copyright (c) 2013 Liip and others; distributed under
//! the MIT licence and the Apache License 2.0.
//!
//! ```
//! use php2rs_phpcr_phpcr_utils::PathHelper;
//!
//! let path = PathHelper::absolutize_path("../b", "/a/c", false, true).unwrap();
//! assert_eq!(path.as_deref(), Some("/a/b"));
//! ```
//!
//! Upstream: none

#![forbid(unsafe_code)]

pub mod cnd;
#[cfg(feature = "console")]
pub mod console;
mod dates;
mod node_helper;
mod path_helper;
#[cfg(feature = "console")]
mod print_r;
pub mod qom;
mod traversing_item_visitor;
mod tree_walker;
mod tree_walker_filter_interface;
mod uuid_helper;
mod value_converter;

pub use node_helper::NodeHelper;
pub use path_helper::PathHelper;
pub use traversing_item_visitor::{Traversal, TraversingItemVisitor, TraversingItemVisitorHooks};
pub use tree_walker::{TreeWalker, TreeWalkerVisitor};
pub use tree_walker_filter_interface::TreeWalkerFilterInterface;
pub use uuid_helper::UUIDHelper;
pub use value_converter::ValueConverter;
