//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/BaseNodeManipulationCommand.php

use php2rs_compatibility_tools::value::Value;
use symfony_console::command::command::Command;
use symfony_console::exception::Result;
use symfony_console::input::input_option::{VALUE_IS_ARRAY, VALUE_REQUIRED};

use super::base_command::{BaseCommand, add_option};
use crate::console::text;

/// The options of the commands that change nodes.
pub trait BaseNodeManipulationCommand: BaseCommand {
    /// Add the options `set-prop`, `remove-prop`, `add-mixin`,
    /// `remove-mixin` and `apply-closure`.
    fn configure_node_manipulation_input(&mut self) -> Result<()>;
}

impl BaseNodeManipulationCommand for Command {
    fn configure_node_manipulation_input(&mut self) -> Result<()> {
        for (name, description) in [
            (
                ("set-prop", Some("p")),
                "Set node property on nodes use foo=bar",
            ),
            (("remove-prop", Some("r")), "Remove property from nodes"),
            (("add-mixin", None), "Add a mixin to the nodes"),
            (("remove-mixin", None), "Remove mixin from the nodes"),
            (
                ("apply-closure", None),
                "Apply a closure to each node, closures are passed PHPCR\\Session and PHPCR\\NodeInterface",
            ),
        ] {
            add_option(
                self,
                name,
                VALUE_REQUIRED | VALUE_IS_ARRAY,
                description,
                Value::Null,
            )?;
        }
        Ok(())
    }
}

/// The values of an option or argument that is an array.
pub(super) fn values(value: &Value) -> Vec<Value> {
    value.as_array().map_or_else(Vec::new, |values| {
        values.iter().map(|(_, value)| value.clone()).collect()
    })
}

/// The texts of an option or argument that is an array.
pub(super) fn texts(value: &Value) -> Vec<String> {
    values(value).iter().map(text).collect()
}
