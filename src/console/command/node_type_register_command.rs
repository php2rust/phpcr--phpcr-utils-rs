//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/NodeTypeRegisterCommand.php

use std::fs::{self, File};
use std::path::Path;

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::constants::PHP_EOL;
use php2rs_phpcr_phpcr::node_type::NodeTypeExistsException;
use php2rs_phpcr_phpcr::{ExceptionClass, SessionInterface};
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::IS_ARRAY;
use symfony_console::input::input_option::VALUE_NONE;
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument, add_option};
use super::base_node_manipulation_command::texts;
use crate::console::error;

const HELP: &str = "Register node types in the PHPCR repository.

This command allows to register node types in the repository that are defined
in a CND (Compact Namespace and Node Type Definition) file as defined in the JCR-283
specification.

Custom node types can be used to define the structure of content repository
nodes, like allowed properties and child nodes together with the namespaces
and their prefix used for the names of node types and properties.

This command allows you to specify multiple files and/or folders:

    $ php app/console phpcr:node-type:register /path/to/nodetype1.cnd /path/to/a/folder

When a folder is specified all files within the folder that have the <comment>.cnd</comment>
extension will be treated as node definition files.

If you use <info>--allow-update</info> existing node type definitions will be overwritten
in the repository.";

/// Registers the node types of CND files.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeTypeRegisterCommand;

impl NodeTypeRegisterCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for NodeTypeRegisterCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\NodeTypeRegisterCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:node-type:register")?
            .set_description("Register node types in the PHPCR repository")
            .set_help(HELP);
        add_argument(
            command,
            "cnd-file",
            Some(IS_ARRAY),
            "Register namespaces and node types from a \"Compact Node Type Definition\" .cnd file(s)",
            Value::Null,
        )?;
        add_option(
            command,
            ("allow-update", None),
            VALUE_NONE,
            "Overwrite existig node type",
            Value::Null,
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let definitions = texts(&input.get_argument("cnd-file")?);
        if definitions.is_empty() {
            return Err(error(
                "InvalidArgumentException",
                "At least one definition (i.e. file or folder) must be specified",
            ));
        }

        let allow_update = input.get_option("allow-update")?.is_truthy();
        let session = command.get_phpcr_session()?;
        let file_paths = file_paths(&definitions)?;
        for file_path in &file_paths {
            let cnd = fs::read(file_path).map_err(|e| {
                error(
                    "RuntimeException",
                    format!("file_get_contents({file_path}): {e}"),
                )
            })?;
            update_from_cnd(
                output,
                &*session,
                &String::from_utf8_lossy(&cnd),
                allow_update,
            )?;
            output.writeln(&format!("Node type definition: <info>{file_path}</info>"))?;
        }
        output.writeln(&format!(
            "{} node definition(s) registered",
            file_paths.len()
        ))?;
        Ok(0)
    }
}

/// Register the node types of one CND text.
fn update_from_cnd(
    output: &mut dyn OutputInterface,
    session: &dyn SessionInterface,
    cnd: &str,
    allow_update: bool,
) -> Result<()> {
    let registered = session
        .get_workspace()
        .and_then(|workspace| workspace.get_node_type_manager())
        .and_then(|manager| manager.register_node_types_cnd(cnd, allow_update));
    let Err(e) = registered else {
        return Ok(());
    };
    if NodeTypeExistsException::is_class_of(&e) && !allow_update {
        output.write(&format!(
            "{PHP_EOL}<error>The node type(s) you tried to register already exist.</error>{PHP_EOL}"
        ))?;
        output.write(&format!(
            "{PHP_EOL}If you want to override the existing definition call this command with the "
        ))?;
        output.write(&format!("<info>--allow-update</info> option.{PHP_EOL}"))?;
    }
    Err(ConsoleError::Thrown(e))
}

/// The files that the arguments name: a folder stands for its CND files.
fn file_paths(definitions: &[String]) -> Result<Vec<String>> {
    let mut file_paths = Vec::new();
    for definition in definitions {
        let path = Path::new(definition);
        if path.is_dir() {
            let failed = |e| error("RuntimeException", format!("opendir({definition}): {e}"));
            for entry in fs::read_dir(path).map_err(failed)? {
                let file = entry.map_err(failed)?.file_name();
                let file = file.to_string_lossy();
                if !file_is_node_type(&file) {
                    continue;
                }
                let file_path = format!("{definition}/{file}");
                if File::open(&file_path).is_err() {
                    return Err(error(
                        "InvalidArgumentException",
                        format!(
                            "Node type definition file '<info>{file}</info>' does not have read permissions."
                        ),
                    ));
                }
                file_paths.push(file_path);
            }
        } else if path.exists() {
            file_paths.push(definition.clone());
        } else {
            return Err(error(
                "InvalidArgumentException",
                format!(
                    "Node type definition file / folder '<info>{definition}</info>' does not exist."
                ),
            ));
        }
    }
    Ok(file_paths)
}

/// Whether the name is that of a CND file.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "upstream compares the case"
)]
fn file_is_node_type(filename: &str) -> bool {
    filename.ends_with(".cnd")
}
