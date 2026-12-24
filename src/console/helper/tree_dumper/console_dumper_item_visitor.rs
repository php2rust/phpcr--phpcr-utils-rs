//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Helper/TreeDumper/ConsoleDumperItemVisitor.php

#![expect(
    clippy::disallowed_types,
    reason = "the visitors for nodes and for properties write to the same output"
)]

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use php2rs_compatibility_tools::value::Thrown;
use symfony_console::output::output::OutputInterface;

use crate::console::into_thrown;

/// The output that the visitors of one walker write to.
pub type SharedOutput<'o> = Rc<RefCell<&'o mut (dyn OutputInterface + 'o)>>;

/// What the visitors for nodes and for properties have in common: the output
/// and the depth.
pub struct ConsoleDumperItemVisitor<'o> {
    output: SharedOutput<'o>,
    level: usize,
}

impl fmt::Debug for ConsoleDumperItemVisitor<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConsoleDumperItemVisitor")
            .field("level", &self.level)
            .finish_non_exhaustive()
    }
}

impl<'o> ConsoleDumperItemVisitor<'o> {
    /// A visitor that writes to `output`.
    pub const fn new(output: SharedOutput<'o>) -> Self {
        Self { output, level: 0 }
    }

    /// The depth of the next item.
    pub fn set_level(&mut self, level: i64) {
        self.level = usize::try_from(level).unwrap_or(0);
    }

    /// The spaces in front of an item `deeper` levels below this one.
    pub(super) fn indent(&self, deeper: usize) -> String {
        "  ".repeat(self.level + deeper)
    }

    /// Write one line.
    pub(super) fn writeln(&self, line: &str) -> Result<(), Thrown> {
        self.output.borrow_mut().writeln(line).map_err(into_thrown)
    }
}
