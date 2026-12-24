//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/NodeDumpCommand.php

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::numeric::int_cast;
use php2rs_phpcr_phpcr::{ExceptionClass, ItemNotFoundException, PathNotFoundException};
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::OPTIONAL;
use symfony_console::input::input_option::{VALUE_NONE, VALUE_OPTIONAL, VALUE_REQUIRED};
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument, add_option};
use crate::UUIDHelper;
use crate::console::helper::DumperOptions;
use crate::console::{error, text};

const HELP: &str =
    "The <info>dump</info> command recursively outputs the name of the node specified
by the <info>identifier</info> argument and its subnodes in a yaml-like style.

If the <info>props</info> option is used the nodes properties are
displayed as yaml arrays.

By default the command filters out system nodes and properties (i.e. nodes and
properties with names starting with 'jcr:'), the <info>--sys-nodes</info> option
allows to turn this filter off.";

/// Writes a node, its descendants and, on request, their properties.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeDumpCommand;

impl NodeDumpCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for NodeDumpCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\NodeDumpCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:node:dump")?
            .set_description("Dump subtrees of the content repository")
            .set_help(HELP);
        add_option(
            command,
            ("sys-nodes", None),
            VALUE_NONE,
            "Also dump system nodes (recommended to use with a depth limit)",
            Value::Null,
        )?;
        add_option(
            command,
            ("props", None),
            VALUE_NONE,
            "Also dump properties of the nodes",
            Value::Null,
        )?;
        add_option(
            command,
            ("identifiers", None),
            VALUE_NONE,
            "Also output node UUID",
            Value::Null,
        )?;
        add_option(
            command,
            ("depth", None),
            VALUE_OPTIONAL,
            "Limit how many level of children to show",
            Value::from("-1"),
        )?;
        add_option(
            command,
            ("max_line_length", None),
            VALUE_OPTIONAL,
            "Limit the maximum characters per property",
            Value::from("120"),
        )?;
        add_option(
            command,
            ("ref-format", Some("uuid")),
            VALUE_REQUIRED,
            "Set the way references should be displayed when dumping reference properties - either \"uuid\" (default) or \"path\"",
            Value::Null,
        )?;
        add_argument(
            command,
            "identifier",
            Some(OPTIONAL),
            "Root path to dump",
            Value::from("/"),
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let session = command.get_phpcr_session()?;
        let dumper_helper = command.get_phpcr_console_dumper_helper()?;

        let identifier = text(&input.get_argument("identifier")?);
        let ref_format = input.get_option("ref-format")?;
        let options = DumperOptions {
            dump_uuids: input.has_parameter_option(&["--identifiers"], false),
            ref_format: text(&ref_format),
            show_props: input.has_parameter_option(&["--props"], false),
            show_sys_nodes: input.has_parameter_option(&["--sys-nodes"], false),
            max_line_length: int_cast(&input.get_option("max_line_length")?),
        };
        if !ref_format.is_null() && !matches!(&*options.ref_format, "uuid" | "path") {
            return Err(error(
                "Exception",
                "The ref-format option must be set to either \"path\" or \"uuid\"",
            ));
        }
        let depth = int_cast(&input.get_option("depth")?);

        let node = if UUIDHelper::is_uuid(&identifier) {
            session.get_node_by_identifier(&identifier)
        } else {
            session.get_node(&identifier, -1)
        };
        let dumped = node.and_then(|node| {
            dumper_helper
                .get_tree_walker(output, &options)
                .traverse(&node, depth, 0)
        });
        match dumped {
            Ok(()) => Ok(0),
            Err(e)
                if PathNotFoundException::is_class_of(&e)
                    || ItemNotFoundException::is_class_of(&e) =>
            {
                output.writeln(&format!(
                    "<error>Path '{identifier}' does not exist</error>"
                ))?;
                Ok(1)
            }
            Err(e) => Err(ConsoleError::Thrown(e)),
        }
    }
}
