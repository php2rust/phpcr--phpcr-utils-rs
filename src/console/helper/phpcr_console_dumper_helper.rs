//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Helper/PhpcrConsoleDumperHelper.php

#![expect(
    clippy::disallowed_types,
    reason = "the two visitors write to the same output, and the two filter lists have the same filter"
)]

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use symfony_console::helper::helper_set::HelperInterface;
use symfony_console::output::output::OutputInterface;

use super::tree_dumper::{
    ConsoleDumperNodeVisitor, ConsoleDumperPropertyVisitor, SystemNodeFilter,
};
use crate::{TreeWalker, TreeWalkerVisitor};

/// What [`PhpcrConsoleDumperHelper::get_tree_walker`] shows.
#[expect(clippy::struct_excessive_bools, reason = "upstream's options")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DumperOptions {
    /// Show the identifiers of the nodes.
    pub dump_uuids: bool,
    /// How to show a reference: `uuid` or `path`.
    pub ref_format: String,
    /// Show the properties.
    pub show_props: bool,
    /// Show the system nodes and properties.
    pub show_sys_nodes: bool,
    /// The number of bytes of a value to show.
    pub max_line_length: i64,
}

impl Default for DumperOptions {
    fn default() -> Self {
        Self {
            dump_uuids: false,
            ref_format: "uuid".to_owned(),
            show_props: false,
            show_sys_nodes: false,
            max_line_length: 120,
        }
    }
}

/// The methods that a subclass of [`PhpcrConsoleDumperHelper`] overrides.
pub trait PhpcrConsoleDumperHelperOverrides: Send + Sync {
    /// Instead of [`PhpcrConsoleDumperHelper::get_tree_walker`].
    fn get_tree_walker<'o>(
        &self,
        helper: &PhpcrConsoleDumperHelper,
        output: &'o mut (dyn OutputInterface + 'o),
        options: &DumperOptions,
    ) -> TreeWalker<'o> {
        helper.parent_get_tree_walker(output, options)
    }
}

/// Makes the tree walkers that write a tree of nodes to the console.
#[derive(Default)]
pub struct PhpcrConsoleDumperHelper {
    overrides: Option<Box<dyn PhpcrConsoleDumperHelperOverrides>>,
}

impl fmt::Debug for PhpcrConsoleDumperHelper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PhpcrConsoleDumperHelper")
            .finish_non_exhaustive()
    }
}

impl PhpcrConsoleDumperHelper {
    /// The helper.
    pub fn new() -> Self {
        Self::default()
    }

    /// The helper of a subclass.
    pub fn with_overrides(overrides: impl PhpcrConsoleDumperHelperOverrides + 'static) -> Self {
        Self {
            overrides: Some(Box::new(overrides)),
        }
    }

    /// A tree walker that writes the nodes, and the properties if the
    /// options say so, to `output`.
    pub fn get_tree_walker<'o>(
        &self,
        output: &'o mut (dyn OutputInterface + 'o),
        options: &DumperOptions,
    ) -> TreeWalker<'o> {
        match &self.overrides {
            Some(overrides) => overrides.get_tree_walker(self, output, options),
            None => self.parent_get_tree_walker(output, options),
        }
    }

    /// [`get_tree_walker`](Self::get_tree_walker) as a subclass calls it of
    /// its parent.
    #[expect(clippy::unused_self, reason = "a method in PHP")]
    pub fn parent_get_tree_walker<'o>(
        &self,
        output: &'o mut (dyn OutputInterface + 'o),
        options: &DumperOptions,
    ) -> TreeWalker<'o> {
        let output = Rc::new(RefCell::new(output));
        let property_visitor = options.show_props.then(|| {
            Box::new(ConsoleDumperPropertyVisitor::new(
                Rc::clone(&output),
                options.max_line_length,
                &options.ref_format,
            )) as Box<dyn TreeWalkerVisitor + 'o>
        });
        let node_visitor = ConsoleDumperNodeVisitor::new(output, options.dump_uuids);
        let mut tree_walker = TreeWalker::new(Box::new(node_visitor), property_visitor);
        if !options.show_sys_nodes {
            let filter = Rc::new(SystemNodeFilter);
            tree_walker.add_node_filter(Rc::clone(&filter) as _);
            tree_walker.add_property_filter(filter);
        }
        tree_walker
    }
}

impl HelperInterface for PhpcrConsoleDumperHelper {
    fn get_name(&self) -> &'static str {
        "phpcr_console_dumper"
    }
}
