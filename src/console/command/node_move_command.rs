//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/NodeMoveCommand.php

use php2rs_compatibility_tools::value::Value;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument};
use crate::console::text;

const HELP: &str = "This command simply moves a node from one path (the source path)
to another (the destination path), it can also be considered
as a rename command.

    $ php bin/phpcr phpcr:move /foobar /barfoo

Note that the parent node of the destination path must already exist.";

/// Moves a node to another path.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeMoveCommand;

impl NodeMoveCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for NodeMoveCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\NodeMoveCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:node:move")?
            .set_description("Moves a node from one path to another")
            .set_help(HELP);
        add_argument(
            command,
            "source",
            Some(REQUIRED),
            "Path of node to move",
            Value::Null,
        )?;
        add_argument(
            command,
            "destination",
            Some(REQUIRED),
            "Destination for node",
            Value::Null,
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let session = command.get_phpcr_session()?;
        let source_path = text(&input.get_argument("source")?);
        let dest_path = text(&input.get_argument("destination")?);

        output.writeln(&format!(
            "<info>Moving </info>{source_path}<info> to </info>{dest_path}"
        ))?;
        session
            .r#move(&source_path, &dest_path)
            .map_err(ConsoleError::Thrown)?;
        session.save().map_err(ConsoleError::Thrown)?;
        Ok(0)
    }
}
