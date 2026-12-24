//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/NodeTouchCommand.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::{ExceptionClass, PathNotFoundException};
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::input::input_option::{VALUE_NONE, VALUE_OPTIONAL};
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument, add_option};
use super::base_node_manipulation_command::{BaseNodeManipulationCommand, texts};
use crate::PathHelper;
use crate::console::helper::NodeOperations;
use crate::console::text;

const HELP: &str = r#"This command allows you to create or modify a node at the specified path.

For example::

  $ ./bin/phpcr phpcr:touch /foobar --type=my:nodetype --set-prop=foo=bar

Will create the node "/foobar" and set (or create) the "foo" property
with a value of "bar".

You can execute the command again to further modify the node. Here we add
the property "bar" and remove the property "foo". We also add the dump option
to output a string reperesentation of the node.

  $ ./bin/phpcr phpcr:touch /foobar --type=my:nodetype --set-prop=bar=myvalue --remove-prop=foo --dump"#;

/// Creates a node, or changes an existing one.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeTouchCommand;

impl NodeTouchCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for NodeTouchCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\NodeTouchCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command.configure_node_manipulation_input()?;
        command
            .set_name("phpcr:node:touch")?
            .set_description("Create or modify a node")
            .set_help(HELP);
        add_argument(
            command,
            "path",
            Some(REQUIRED),
            "Path at which to create the new node",
            Value::Null,
        )?;
        add_option(
            command,
            ("type", Some("t")),
            VALUE_OPTIONAL,
            "Node type, default nt:unstructured",
            Value::from("nt:unstructured"),
        )?;
        add_option(
            command,
            ("dump", Some("d")),
            VALUE_NONE,
            "Dump a string reperesentation of the created / modified node.",
            Value::Null,
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let helper = command.get_phpcr_helper()?;
        let session = command.get_phpcr_session()?;

        let path = text(&input.get_argument("path")?);
        let node_type = input.get_option("type")?;
        let has_type = !node_type.is_null();
        let node_type = text(&node_type);
        let operations = NodeOperations {
            set_prop: texts(&input.get_option("set-prop")?),
            remove_prop: texts(&input.get_option("remove-prop")?),
            add_mixins: texts(&input.get_option("add-mixin")?),
            remove_mixins: texts(&input.get_option("remove-mixin")?),
            apply_closures: Vec::new(),
            dump: input.get_option("dump")?.is_truthy(),
        };

        let node = match session.get_node(&path, -1) {
            Ok(node) => {
                let existing = node
                    .get_primary_node_type()
                    .map_err(ConsoleError::Thrown)?
                    .get_name()
                    .unwrap_or_default();
                output.writeln(&format!(
                    "<info>Node at path </info>{path} <info>already exists and has primary type</info> {existing}."
                ))?;
                if !has_type || existing != node_type {
                    output.writeln(&format!(
                        "<error>You have specified node type \"{node_type}\" but the existing node is of type \"{existing}\"</error>"
                    ))?;
                    return Ok(1);
                }
                node
            }
            Err(e) if PathNotFoundException::is_class_of(&e) => {
                let node_name = PathHelper::get_node_name(&path).map_err(ConsoleError::Thrown)?;
                let parent_path =
                    PathHelper::get_parent_path(&path).map_err(ConsoleError::Thrown)?;
                let parent_node = match session.get_node(&parent_path, -1) {
                    Err(e) if PathNotFoundException::is_class_of(&e) => {
                        output.writeln(&format!(
                            "<error>Parent path \"{parent_path}\" does not exist</error>"
                        ))?;
                        return Ok(2);
                    }
                    parent_node => parent_node.map_err(ConsoleError::Thrown)?,
                };
                output.writeln(&format!(
                    "<info>Creating node: </info> {path} [{node_type}]"
                ))?;
                parent_node
                    .add_node(&node_name, has_type.then_some(&*node_type))
                    .map_err(ConsoleError::Thrown)?
            }
            Err(e) => return Err(ConsoleError::Thrown(e)),
        };

        helper.process_node(output, &node, &operations)?;
        session.save().map_err(ConsoleError::Thrown)?;
        Ok(0)
    }
}
