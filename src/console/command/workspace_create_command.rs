//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/WorkspaceCreateCommand.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::repository_interface::OPTION_WORKSPACE_MANAGEMENT_SUPPORTED;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::input::input_option::VALUE_NONE;
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument, add_option};
use crate::console::text;

const HELP: &str =
    "The <info>workspace:create</info> command creates a workspace with the specified name.
It will fail if a workspace with that name already exists or if the repository implementation
does not support the workspace creation operation.";

/// Creates a workspace.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceCreateCommand;

impl WorkspaceCreateCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for WorkspaceCreateCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\WorkspaceCreateCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:workspace:create")?
            .set_description("Create a workspace in the configured repository")
            .set_help(HELP);
        add_argument(
            command,
            "name",
            Some(REQUIRED),
            "Name of the workspace to create",
            Value::Null,
        )?;
        add_option(
            command,
            ("ignore-existing", None),
            VALUE_NONE,
            "If set, an existing workspace will return a success code",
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
        let workspace_name = text(&input.get_argument("name")?);
        let workspace = session.get_workspace().map_err(ConsoleError::Thrown)?;
        let repository = session.get_repository().map_err(ConsoleError::Thrown)?;

        if !repository
            .get_descriptor(OPTION_WORKSPACE_MANAGEMENT_SUPPORTED)
            .map_err(ConsoleError::Thrown)?
            .is_truthy()
        {
            output.writeln(
                "<error>Your PHPCR implementation does not support \
                 workspace management. Please refer to the documentation \
                 of your PHPCR implementation to learn how to create a workspace.</error>",
            )?;
            return Ok(1);
        }

        if workspace
            .get_accessible_workspace_names()
            .map_err(ConsoleError::Thrown)?
            .contains(&workspace_name)
        {
            output.writeln(&format!(
                "<comment>This repository already has a workspace called \"{workspace_name}\"</comment>"
            ))?;
            let ignore_existing = input.get_option("ignore-existing")?.is_truthy();
            return Ok(if ignore_existing { 0 } else { 2 });
        }

        workspace
            .create_workspace(&workspace_name, None)
            .map_err(ConsoleError::Thrown)?;
        output.writeln(&format!(
            "<info>Created workspace \"{workspace_name}\".</info>"
        ))?;
        Ok(0)
    }
}
