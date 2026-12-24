//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/WorkspaceQueryCommand.php

use std::time::Instant;

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::numeric::int_cast;
use php2rs_phpcr_phpcr::php::var_export;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::input::input_option::VALUE_OPTIONAL;
use symfony_console::output::output::OutputInterface;

use super::base_command::{BaseCommand, add_argument, add_option};
use crate::console::text;

const HELP: &str =
    "The <info>query</info> command executes a JCR query statement on the content repository";

/// Runs a query and writes the rows that it finds.
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceQueryCommand;

impl WorkspaceQueryCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for WorkspaceQueryCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\WorkspaceQueryCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("phpcr:workspace:query")?
            .set_description("Execute a JCR SQL2 statement")
            .set_help(HELP);
        add_argument(
            command,
            "query",
            Some(REQUIRED),
            "A query statement to execute",
            Value::Null,
        )?;
        add_option(
            command,
            ("language", Some("l")),
            VALUE_OPTIONAL,
            "The query language (e.g. jcr-sql2",
            Value::from("jcr-sql2"),
        )?;
        add_option(
            command,
            ("limit", None),
            VALUE_OPTIONAL,
            "The query limit",
            Value::Int(0),
        )?;
        add_option(
            command,
            ("offset", None),
            VALUE_OPTIONAL,
            "The query offset",
            Value::Int(0),
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let sql = text(&input.get_argument("query")?);
        let language = text(&input.get_option("language")?);
        let limit = input.get_option("limit")?;
        let offset = input.get_option("offset")?;

        let query = command
            .get_phpcr_helper()?
            .create_query(&language, &sql)
            .map_err(ConsoleError::Thrown)?;
        if limit.is_truthy() {
            query
                .set_limit(int_cast(&limit))
                .map_err(ConsoleError::Thrown)?;
        }
        if offset.is_truthy() {
            query
                .set_offset(int_cast(&offset))
                .map_err(ConsoleError::Thrown)?;
        }

        output.writeln(&format!(
            "<info>Executing, language:</info> {}",
            query.get_language().map_err(ConsoleError::Thrown)?
        ))?;
        let start = Instant::now();
        let result = query.execute().map_err(ConsoleError::Thrown)?;
        let elapsed = start.elapsed();

        output.writeln("Results:\n")?;
        for (i, row) in result
            .get_iterator()
            .map_err(ConsoleError::Thrown)?
            .enumerate()
        {
            let row = row.map_err(ConsoleError::Thrown)?;
            output.writeln(&format!(
                "\n{}. Row (Path: {}, Score: {}):",
                i + 1,
                row.get_path(None)
                    .map_err(ConsoleError::Thrown)?
                    .unwrap_or_default(),
                text(&Value::Float(
                    row.get_score(None).map_err(ConsoleError::Thrown)?
                ))
            ))?;
            for entry in row.get_iterator().map_err(ConsoleError::Thrown)? {
                let (column, value) = entry.map_err(ConsoleError::Thrown)?;
                output.writeln(&format!(
                    "{column}: {}",
                    String::from_utf8_lossy(&var_export(&value))
                ))?;
            }
        }
        output.writeln(&format!(
            "<info>{:.2} seconds</info>",
            elapsed.as_secs_f64()
        ))?;
        Ok(0)
    }
}
