//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/WorkspacePurgeCommand.php

use php2rs_compatibility_tools::value::Value;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::VALUE_NONE;
use symfony_console::output::output::OutputInterface;
use symfony_console::question::question::Question;

use super::base_command::{BaseCommand, add_option};
use crate::NodeHelper;

const HELP: &str = "The <info>phpcr:workspace:purge</info> command removes all nodes except the
system nodes and all non-system properties of the root node from the workspace.";

/// Removes all the nodes of a workspace, but not the system nodes.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspacePurgeCommand;

impl WorkspacePurgeCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for WorkspacePurgeCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\WorkspacePurgeCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:workspace:purge")?
            .set_description("Remove all nodes from a workspace")
            .set_help(HELP);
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
        let mut force = input.get_option("force")?.is_truthy();
        let workspace_name = session
            .get_workspace()
            .and_then(|workspace| workspace.get_name())
            .map_err(ConsoleError::Thrown)?;
        if !force {
            let question = Question::confirmation(
                format!(
                    "<question>Are you sure you want to purge workspace \"{workspace_name}\" Y/N ?</question>"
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

        output.writeln(&format!("<info>Purging workspace:</info> {workspace_name}"))?;
        NodeHelper::purge_workspace(&*session).map_err(ConsoleError::Thrown)?;
        session.save().map_err(ConsoleError::Thrown)?;
        Ok(0)
    }
}
