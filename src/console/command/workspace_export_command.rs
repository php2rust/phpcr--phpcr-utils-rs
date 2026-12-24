//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/WorkspaceExportCommand.php

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::path::realpath;
use php2rs_compatibility_tools::value::stream::fopen;
use php2rs_phpcr_phpcr::repository_interface::OPTION_XML_EXPORT_SUPPORTED;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::input::input_option::VALUE_OPTIONAL;
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument, add_option};
use crate::console::text;

const HELP: &str =
    "The <info>export</info> command uses the PHPCR SessionInterface::exportSystemView
method to export parts of the repository into an XML document.

If the <info>path</info> option is set, given path is exported.
Otherwise the entire repository is exported.";

/// Writes a part of the repository to an XML file.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceExportCommand;

impl WorkspaceExportCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for WorkspaceExportCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\WorkspaceExportCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:workspace:export")?
            .set_description("Export nodes from the repository, either to the JCR system view format or the document view format")
            .set_help(HELP);
        add_argument(
            command,
            "filename",
            Some(REQUIRED),
            "The xml file to export to",
            Value::Null,
        )?;
        add_option(
            command,
            ("path", Some("p")),
            VALUE_OPTIONAL,
            "Path of the node to export",
            Value::from("/"),
        )?;
        add_option(
            command,
            ("skip_binary", None),
            VALUE_OPTIONAL,
            "Set to \"yes\" to skip binaries",
            Value::from("no"),
        )?;
        add_option(
            command,
            ("recurse", None),
            VALUE_OPTIONAL,
            "Set to \"no\" to prevent recursion",
            Value::from("yes"),
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let session = command.get_phpcr_session()?;
        let repository = session.get_repository().map_err(ConsoleError::Thrown)?;
        if !repository
            .get_descriptor(OPTION_XML_EXPORT_SUPPORTED)
            .map_err(ConsoleError::Thrown)?
            .is_truthy()
        {
            output.writeln("<error>This repository does not support xml export</error>")?;
            return Ok(1);
        }

        let path = text(&input.get_option("path")?);
        let filename = text(&input.get_argument("filename")?);
        let Ok(Some(stream)) = fopen(filename.as_bytes(), b"w") else {
            output.writeln(&format!(
                "<error>Failed to create file \"{filename}\" for writing."
            ))?;
            return Ok(2);
        };

        let skip_binary = text(&input.get_option("skip_binary")?) == "yes";
        let no_recurse = text(&input.get_option("recurse")?) == "no";
        session
            .export_system_view(&path, &stream, skip_binary, no_recurse)
            .map_err(ConsoleError::Thrown)?;

        let workspace_name = session
            .get_workspace()
            .and_then(|workspace| workspace.get_name())
            .map_err(ConsoleError::Thrown)?;
        let real_path = realpath(filename.as_bytes()).unwrap_or_default();
        output.writeln(&format!(
            "<info>Successfully exported workspace \"{workspace_name}\", path \"{path}\" to file \"{}\".</info>",
            String::from_utf8_lossy(&real_path)
        ))?;
        Ok(0)
    }
}
