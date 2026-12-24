//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/NodeRemoveCommand.php

use php2rs_compatibility_tools::value::Value;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::input::input_option::VALUE_NONE;
use symfony_console::output::output::OutputInterface;
use symfony_console::question::question::Question;

use super::base_command::{BaseCommand, add_argument, add_option};
use crate::console::{error, text};

const HELP: &str = "The <info>phpcr:node:remove</info> command will remove the given node or the
children of the given node according to the options given.

Remove specified node and its children:

    $ php bin/phpcr phpcr:node:remove /cms/content/blog

Remove only the children of the specified node

    $ php bin/phpcr phpcr:node:remove /cms/content/blog --only-children";

/// Removes a node, or only its children.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeRemoveCommand;

impl NodeRemoveCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for NodeRemoveCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\NodeRemoveCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:node:remove")?
            .set_description("Remove content from the repository")
            .set_help(HELP);
        add_argument(
            command,
            "path",
            Some(REQUIRED),
            "Path of the node to purge",
            Value::Null,
        )?;
        add_option(
            command,
            ("force", None),
            VALUE_NONE,
            "Use to bypass the confirmation dialog",
            Value::Null,
        )?;
        add_option(
            command,
            ("only-children", None),
            VALUE_NONE,
            "Use to only purge children of specified path",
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
        let path = text(&input.get_argument("path")?);
        let mut force = input.get_option("force")?.is_truthy();
        let only_children = input.get_option("only-children")?.is_truthy();

        if path == "/" {
            // With only the children it does not work either: it would try to
            // remove system nodes.
            return Err(error(
                "InvalidArgumentException",
                "Can not delete root node (path \"/\"), please use the \
                 workspace:purge command instead to purge the whole workspace.",
            ));
        }

        if !force {
            let workspace_name = session
                .get_workspace()
                .and_then(|workspace| workspace.get_name())
                .map_err(ConsoleError::Thrown)?;
            let what = if only_children {
                "the children of path"
            } else {
                "the path"
            };
            let question = Question::confirmation(
                format!(
                    "<question>Are you sure you want to recursively delete {what} \"{path}\" \
                     from workspace \"{workspace_name}\" Y/N ?</question>"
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

        let removing = "<comment>></comment> <info>Removing: </info>";
        if only_children {
            let base_node = session.get_node(&path, 0).map_err(ConsoleError::Thrown)?;
            for entry in base_node
                .get_nodes(None, None)
                .map_err(ConsoleError::Thrown)?
            {
                let (_, child_node) = entry.map_err(ConsoleError::Thrown)?;
                let child_node_path = child_node.get_path().map_err(ConsoleError::Thrown)?;
                child_node.remove().map_err(ConsoleError::Thrown)?;
                output.writeln(&format!("{removing}{child_node_path}"))?;
            }
        } else {
            session.remove_item(&path).map_err(ConsoleError::Thrown)?;
            output.writeln(&format!("{removing}{path}"))?;
        }
        session.save().map_err(ConsoleError::Thrown)?;
        Ok(0)
    }
}
