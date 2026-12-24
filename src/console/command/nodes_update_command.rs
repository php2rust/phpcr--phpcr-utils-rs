//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/NodesUpdateCommand.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::numeric::int_cast;
use php2rs_compatibility_tools::value::{PhpString, Value};
use php2rs_phpcr_phpcr::query::QueryResultInterface;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::input::input_option::{VALUE_OPTIONAL, VALUE_REQUIRED};
use symfony_console::output::output::OutputInterface;
use symfony_console::question::question::Question;

use super::base_command::{BaseCommand, add_option};
use super::base_node_manipulation_command::{BaseNodeManipulationCommand, texts, values};
use crate::console::helper::NodeOperations;
use crate::console::{error, text};

const HELP: &str = r#"The <info>phpcr:nodes:update</info> can manipulate the properties of nodes
found using the given query.

For example, to set the property <comment>foo</comment> to <comment>bar</comment> on all unstructured nodes:

    <info>php bin/phpcr phpcr:nodes:update --query="SELECT * FROM [nt:unstructured]" --set-prop=foo=bar</info>

Or to update only nodes matching a certain criteria:

    <info>php bin/phpcr phpcr:nodes:update \
        --query="SELECT * FROM [nt:unstructured] WHERE [phpcr:class]=\"Some\Class\Here\"" \
        --add-mixin=mix:mimetype</info>

The options for manipulating nodes are the same as with the
<info>node:touch</info> command and
can be repeated to update multiple properties.

If you have an advanced use case you can use the <comment>--apply-closure</comment> option:

    <info>php bin/phpcr phpcr:nodes:update \
        --query="SELECT * FROM [nt:unstructured] WHERE [phpcr:class]=\"Some\Class\Here\"" \
        --apply-closure="\$session->doSomething(); \$node->setProperty('foo', 'bar');"</info>

For each node in the result set, the closure will be passed the current
<comment>PHPCR\SessionInterface</comment> implementation and the node (<comment>PHPCR\NodeInterface</comment>) as <comment>$session</comment> and <comment>$node</comment>."#;

/// Changes the nodes that a query finds.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodesUpdateCommand;

impl NodesUpdateCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for NodesUpdateCommand {
    fn class(&self) -> &'static str {
        "PHPCR\\Util\\Console\\Command\\NodesUpdateCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command.configure_node_manipulation_input()?;
        command
            .set_name("phpcr:nodes:update")?
            .set_description("Command to manipulate the nodes in the workspace.")
            .set_help(HELP);
        add_option(
            command,
            ("query", None),
            VALUE_REQUIRED,
            "Query used to select the nodes",
            Value::Null,
        )?;
        add_option(
            command,
            ("query-language", Some("l")),
            VALUE_OPTIONAL,
            "The query language (e.g. sql, jcr_sql2)",
            Value::from("jcr-sql2"),
        )?;
        add_option(
            command,
            ("persist-counter", Some("c")),
            VALUE_OPTIONAL,
            "Save the session every x requests",
            Value::from("100"),
        )
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let query = text(&input.get_option("query")?);
        let query_language = text(&input.get_option("query-language")?).to_ascii_uppercase();
        let persist_counter = int_cast(&input.get_option("persist-counter")?);
        let operations = NodeOperations {
            set_prop: texts(&input.get_option("set-prop")?),
            remove_prop: texts(&input.get_option("remove-prop")?),
            add_mixins: texts(&input.get_option("add-mixin")?),
            remove_mixins: texts(&input.get_option("remove-mixin")?),
            apply_closures: values(&input.get_option("apply-closure")?),
            dump: false,
        };
        let no_interaction = input.get_option("no-interaction")?.is_truthy();
        let helper = command.get_phpcr_helper()?;
        let session = command.get_phpcr_session()?;

        // The texts that are false in PHP.
        if matches!(&*query, "" | "0") {
            return Err(error(
                "InvalidArgumentException",
                "You must provide a SELECT query, e.g. --query=\"SELECT * FROM [nt:unstructured]\"",
            ));
        }
        if !query
            .as_bytes()
            .get(..6)
            .is_some_and(|start| start.eq_ignore_ascii_case(b"SELECT"))
        {
            return Err(error(
                "InvalidArgumentException",
                format!("Query doesn't look like a SELECT query: '{query}'"),
            ));
        }

        let result = helper
            .create_query(&query_language, &query)
            .and_then(|query| query.execute())
            .map_err(ConsoleError::Thrown)?;
        if !no_interaction && !should_execute(command, input, output, &result)? {
            return Ok(0);
        }

        let mut persist_in = persist_counter;
        for (i, row) in result
            .get_iterator()
            .map_err(ConsoleError::Thrown)?
            .enumerate()
        {
            let row = row.map_err(ConsoleError::Thrown)?;
            output.writeln(&format!(
                "<info>Updating node:</info> [{i}] {}.",
                row.get_path(None)
                    .map_err(ConsoleError::Thrown)?
                    .unwrap_or_default()
            ))?;
            let node = row
                .get_node(None)
                .map_err(ConsoleError::Thrown)?
                .ok_or_else(|| {
                    error(
                        "TypeError",
                        "PHPCR\\Util\\Console\\Helper\\PhpcrHelper::processNode(): Argument #2 ($node) must be of type PHPCR\\NodeInterface, null given",
                    )
                })?;
            helper.process_node(output, &node, &operations)?;

            persist_in -= 1;
            if persist_in == 0 {
                output.writeln("<info>Saving nodes processed so far...</info>")?;
                session.save().map_err(ConsoleError::Thrown)?;
                persist_in = persist_counter;
            }
        }

        output.writeln("<info>Saving session...</info>")?;
        session.save().map_err(ConsoleError::Thrown)?;
        output.writeln("<info>Done.</info>")?;
        Ok(0)
    }
}

/// Ask whether to change the nodes.
///
/// As in PHP, the answer of a confirmation is `true` or `false` and never one
/// of the texts below, so the command asks until the input ends. Use
/// `--no-interaction`.
fn should_execute(
    command: &Command,
    input: &Input,
    output: &mut dyn OutputInterface,
    result: &Arc<dyn QueryResultInterface>,
) -> Result<bool> {
    if !input.is_interactive() {
        // PHP asks here until it has no more memory.
        return Err(error(
            "RuntimeException",
            "The command cannot ask for a confirmation. Use --no-interaction.",
        ));
    }
    let rows = result.get_rows().map_err(ConsoleError::Thrown)?.count();
    let question = Question::confirmation(
        format!(
            "<question>About to update {rows} nodes. Enter \"Y\" to continue, \"N\" to cancel or \"L\" to list.</question>"
        ),
        true,
        None,
    );
    let question_helper = command.get_question_helper()?;
    loop {
        let response = question_helper.ask(input, output, &question)?;
        match response.as_string().map(PhpString::as_bytes) {
            Some(b"L") => {
                let rows = result.get_iterator().map_err(ConsoleError::Thrown)?;
                for (i, row) in rows.enumerate() {
                    let path = row
                        .and_then(|row| row.get_path(None))
                        .map_err(ConsoleError::Thrown)?;
                    output.writeln(&format!(" - [{i}] {}", path.unwrap_or_default()))?;
                }
            }
            Some(b"N") => return Ok(false),
            Some(b"Y") => return Ok(true),
            _ => {}
        }
    }
}
