//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Helper/TreeDumper/ConsoleDumperNodeVisitor.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::{Item, ItemVisitorInterface};

use super::{ConsoleDumperItemVisitor, SharedOutput};
use crate::TreeWalkerVisitor;

/// Writes the name of each node.
#[expect(clippy::struct_excessive_bools, reason = "upstream's properties")]
#[derive(Debug)]
pub struct ConsoleDumperNodeVisitor<'o> {
    base: ConsoleDumperItemVisitor<'o>,
    identifiers: bool,
    show_full_path: bool,
}

impl<'o> ConsoleDumperNodeVisitor<'o> {
    /// - `identifiers`: whether to write the identifiers of the nodes too
    pub const fn new(output: SharedOutput<'o>, identifiers: bool) -> Self {
        Self {
            base: ConsoleDumperItemVisitor::new(output),
            identifiers,
            show_full_path: false,
        }
    }
}

impl ItemVisitorInterface for ConsoleDumperNodeVisitor<'_> {
    fn visit(&mut self, item: &Item) -> Result<(), Thrown> {
        let Item::Node(node) = item else {
            return Err(Thrown::new(
                "Exception",
                "Internal error: did not expect to visit a non-node object: PHPCR\\PropertyInterface",
                0,
            ));
        };
        let name = if node.get_depth()? == 0 {
            "ROOT".to_owned()
        } else if self.show_full_path {
            node.get_path()?
        } else {
            node.get_name()?
        };

        let mut out = format!("{}<comment>{name}</comment>", self.base.indent(0));
        if self.identifiers {
            let identifier = node.get_identifier()?;
            // The texts that are false in PHP.
            if !matches!(&*identifier, "" | "0") {
                out.extend(["(", &identifier, ")"]);
            }
        }
        out.push(':');
        self.base.writeln(&out)
    }
}

impl TreeWalkerVisitor for ConsoleDumperNodeVisitor<'_> {
    fn set_level(&mut self, level: i64) {
        self.base.set_level(level);
    }

    fn set_show_full_path(&mut self, show_full_path: bool) {
        self.show_full_path = show_full_path;
    }
}
