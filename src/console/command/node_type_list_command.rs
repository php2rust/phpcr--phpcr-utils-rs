//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/NodeTypeListCommand.php

use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use super::base_command::BaseCommand;

const HELP: &str = "This command lists all of the available node types and their subtypes
in the PHPCR repository.";

/// Lists the node types of the repository.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeTypeListCommand;

impl NodeTypeListCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for NodeTypeListCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\NodeTypeListCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:node-type:list")?
            .set_description("List all available node types in the repository")
            .set_help(HELP);
        Ok(())
    }

    fn execute(
        &mut self,
        command: &mut Command,
        _input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let session = command.get_phpcr_session()?;
        let node_types = session
            .get_workspace()
            .and_then(|workspace| workspace.get_node_type_manager())
            .and_then(|manager| manager.get_all_node_types())
            .map_err(ConsoleError::Thrown)?;

        for entry in node_types {
            let (name, node_type) = entry.map_err(ConsoleError::Thrown)?;
            output.writeln(&format!("<info>{name}</info>"))?;

            let super_types = node_type
                .get_supertype_names()
                .map_err(ConsoleError::Thrown)?;
            if !super_types.is_empty() {
                output.writeln("  <comment>Supertypes:</comment>")?;
                for super_type in super_types {
                    output.writeln(&format!("    <comment>></comment> {super_type}"))?;
                }
            }
        }
        Ok(0)
    }
}
