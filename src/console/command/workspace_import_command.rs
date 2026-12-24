//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/WorkspaceImportCommand.php

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::path::realpath;
use php2rs_phpcr_phpcr::import_uuid_behavior_interface::{
    IMPORT_UUID_COLLISION_REMOVE_EXISTING, IMPORT_UUID_COLLISION_REPLACE_EXISTING,
    IMPORT_UUID_COLLISION_THROW, IMPORT_UUID_CREATE_NEW,
};
use php2rs_phpcr_phpcr::repository_interface::OPTION_XML_IMPORT_SUPPORTED;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{VALUE_OPTIONAL, VALUE_REQUIRED};
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument, add_option};
use crate::console::text;

const HELP: &str =
    "The <info>import</info> command uses the PHPCR SessionInterface::importXml method
to import an XML document into the repository. If the document is in the JCR
system view format, it is interpreted according to the spec, otherwise it is
treated as document view format, meaning XML elements are translated to nodes
and XML attributes into properties.

If the <info>parentpath</info> option is set, the document is imported to that
path. Otherwise the document is imported at the repository root.

The optional <info>uuid-behavior</info> option describes how UUIDs should be
handled. The following options are available:

* <info>new</info> recreate a new uuid for each imported node;
* <info>remove</info> on collision, remove the old node from the repository and
  put the imported data in the tree;
* <info>replace</info> on collision, replace the existing node with the one being
  imported. All children of the imported node also go to the new path;
* <info>throw</info> throw an exception on uuid collision.
";

/// Reads an XML file into the repository.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceImportCommand;

impl WorkspaceImportCommand {
    /// The values of the option `uuid-behavior`.
    pub const UUID_BEHAVIOR: [(&str, i64); 4] = [
        ("new", IMPORT_UUID_CREATE_NEW),
        ("remove", IMPORT_UUID_COLLISION_REMOVE_EXISTING),
        ("replace", IMPORT_UUID_COLLISION_REPLACE_EXISTING),
        ("throw", IMPORT_UUID_COLLISION_THROW),
    ];

    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for WorkspaceImportCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\WorkspaceImportCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:workspace:import")?
            .set_description("Import xml data into the repository, either in JCR system view format or arbitrary xml")
            .set_help(HELP);
        add_argument(
            command,
            "filename",
            None,
            "The xml file to import",
            Value::Null,
        )?;
        add_option(
            command,
            ("parentpath", Some("p")),
            VALUE_OPTIONAL,
            "Repository path to the parent where to import the file contents",
            Value::from("/"),
        )?;
        add_option(
            command,
            ("uuid-behavior", None),
            VALUE_REQUIRED,
            "How to handle UUID collisions during the import",
            Value::from("new"),
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let filename = text(&input.get_argument("filename")?);
        let parent_path = text(&input.get_option("parentpath")?);
        let session = command.get_phpcr_session()?;
        let repository = session.get_repository().map_err(ConsoleError::Thrown)?;
        if !repository
            .get_descriptor(OPTION_XML_IMPORT_SUPPORTED)
            .map_err(ConsoleError::Thrown)?
            .is_truthy()
        {
            output.writeln("<error>This repository does not support xml import</error>")?;
            return Ok(1);
        }

        let uuid_behavior = text(&input.get_option("uuid-behavior")?);
        let Some((_, behavior)) = Self::UUID_BEHAVIOR
            .iter()
            .find(|(name, _)| *name == uuid_behavior)
        else {
            output.writeln(&format!(
                "<error>UUID-Behavior \"{uuid_behavior}\" is not supported</error>"
            ))?;
            output.writeln(&format!(
                "Supported behaviors are {}",
                Self::UUID_BEHAVIOR.map(|(name, _)| name).join(", ")
            ))?;
            return Ok(1);
        };

        session
            .import_xml(&parent_path, &filename, *behavior)
            .map_err(ConsoleError::Thrown)?;
        session.save().map_err(ConsoleError::Thrown)?;

        let workspace_name = session
            .get_workspace()
            .and_then(|workspace| workspace.get_name())
            .map_err(ConsoleError::Thrown)?;
        let real_path = realpath(filename.as_bytes()).unwrap_or_default();
        output.writeln(&format!(
            "<info>Successfully imported file \"{}\" to path \"{parent_path}\" in workspace \"{workspace_name}\".</info>",
            String::from_utf8_lossy(&real_path)
        ))?;
        Ok(0)
    }
}
