//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/WorkspaceDeleteCommand.php

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::repository_interface::OPTION_WORKSPACE_MANAGEMENT_SUPPORTED;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::input::input_option::VALUE_NONE;
use symfony_console::output::output::OutputInterface;
use symfony_console::question::question::Question;

use super::base_command::{BaseCommand, add_argument, add_option};
use crate::console::text;

const HELP: &str =
    "The <info>workspace:delete</info> command deletes the workspace with the specified name if it
exists. If the workspace with that name does not yet exist, the command will not fail.
However, if the workspace does exist but the repository implementation does not support
the delete operation, the command will fail.";

/// Deletes a workspace.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceDeleteCommand;

impl WorkspaceDeleteCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for WorkspaceDeleteCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\WorkspaceDeleteCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:workspace:delete")?
            .set_description("Delete a workspace from the configured repository")
            .set_help(HELP);
        add_argument(
            command,
            "name",
            Some(REQUIRED),
            "Name of the workspace to delete",
            Value::Null,
        )?;
        add_option(
            command,
            ("force", None),
            VALUE_NONE,
            "Use to bypass the confirmation dialog",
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

        if !workspace
            .get_accessible_workspace_names()
            .map_err(ConsoleError::Thrown)?
            .contains(&workspace_name)
        {
            output.writeln(&format!("Workspace '{workspace_name}' does not exist."))?;
            return Ok(0);
        }

        if !repository
            .get_descriptor(OPTION_WORKSPACE_MANAGEMENT_SUPPORTED)
            .map_err(ConsoleError::Thrown)?
            .is_truthy()
        {
            output.writeln(
                "<error>Your PHPCR implementation does not support \
                 workspace management. Please refer to the documentation \
                 of your PHPCR implementation to learn how to remove a workspace.</error>",
            )?;
            return Ok(1);
        }

        let mut force = input.get_option("force")?.is_truthy();
        if !force {
            let question = Question::confirmation(
                format!(
                    "<question>Are you sure you want to delete workspace \"{workspace_name}\" Y/N ?</question>"
                ),
                false,
                None,
            );
            force = command
                .get_question_helper()?
                .ask(input, output, &question)?
                .is_truthy();
        }
        if !force {
            output.writeln("<error>Aborted</error>")?;
            return Ok(1);
        }

        workspace
            .delete_workspace(&workspace_name)
            .map_err(ConsoleError::Thrown)?;
        output.writeln(&format!("Deleted workspace '{workspace_name}'."))?;
        Ok(0)
    }
}
