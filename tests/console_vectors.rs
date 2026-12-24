//! The commands and the dump of a tree as PHP 8.4.27 answers
//! (`tests/data/phpcr_utils.json`, `oracle/recorders/phpcr_utils.php`).
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::value::vectors::decode;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr_utils::console::application;
use php2rs_phpcr_phpcr_utils::console::command::{
    NodeDumpCommand, NodeMoveCommand, NodeRemoveCommand, NodeTouchCommand, NodeTypeListCommand,
    NodeTypeRegisterCommand, NodesUpdateCommand, WorkspaceCreateCommand, WorkspaceDeleteCommand,
    WorkspaceExportCommand, WorkspaceImportCommand, WorkspaceListCommand, WorkspacePurgeCommand,
    WorkspaceQueryCommand,
};
use php2rs_phpcr_phpcr_utils::console::helper::{DumperOptions, PhpcrConsoleDumperHelper};
use serde_json::{Value as Json, json};
use symfony_console::command::command::Command;
use symfony_console::helper::helper_set::HelperSet;
use symfony_console::output::output::BufferedOutput;

use crate::tree_support::{root, start};
use crate::vectors::check;

fn commands() -> Vec<Command> {
    [
        NodeDumpCommand::command(),
        NodeMoveCommand::command(),
        NodeRemoveCommand::command(),
        NodeTouchCommand::command(),
        NodeTypeListCommand::command(),
        NodeTypeRegisterCommand::command(),
        NodesUpdateCommand::command(),
        WorkspaceCreateCommand::command(),
        WorkspaceDeleteCommand::command(),
        WorkspaceExportCommand::command(),
        WorkspaceImportCommand::command(),
        WorkspaceListCommand::command(),
        WorkspacePurgeCommand::command(),
        WorkspaceQueryCommand::command(),
    ]
    .into_iter()
    .map(Result::unwrap)
    .collect()
}

/// The names, texts, arguments and options of the commands.
#[test]
fn commands_as_php() {
    let data: Json = serde_json::from_str(include_str!("data/phpcr_utils.json")).unwrap();
    let recorded = data["commands"].as_array().unwrap();
    let commands = commands();
    assert_eq!(commands.len(), recorded.len());
    for (command, expected) in commands.iter().zip(recorded) {
        let name = command.get_name().unwrap();
        assert_eq!(name, expected[0]);
        assert_eq!(command.get_description(), expected[1], "{name}");
        assert_eq!(command.get_help(), expected[2], "{name}");

        let definition = command.get_definition();
        let arguments = expected[3].as_array().unwrap();
        assert_eq!(definition.get_arguments().len(), arguments.len(), "{name}");
        for (argument, expected) in definition.get_arguments().iter().zip(arguments) {
            let actual = json!([
                argument.get_name(),
                argument.is_required(),
                argument.is_array(),
                argument.get_description(),
            ]);
            assert_eq!(
                actual,
                Json::from(&expected.as_array().unwrap()[..4]),
                "{name}"
            );
            assert_eq!(
                *argument.get_default(),
                decode(&expected[4]).unwrap(),
                "{name} {actual}"
            );
        }

        let options = expected[4].as_array().unwrap();
        assert_eq!(definition.get_options().len(), options.len(), "{name}");
        for (option, expected) in definition.get_options().iter().zip(options) {
            let actual = json!([
                option.get_name(),
                option.get_shortcut(),
                option.is_value_required(),
                option.is_value_optional(),
                option.is_array(),
                option.get_description(),
            ]);
            assert_eq!(
                actual,
                Json::from(&expected.as_array().unwrap()[..6]),
                "{name}"
            );
            assert_eq!(
                *option.get_default(),
                decode(&expected[6]).unwrap(),
                "{name} {actual}"
            );
        }
    }
}

fn dump(which: &Json, options: &DumperOptions, depth: i64) -> Result<Value, Thrown> {
    let node = if which == "a" { start() } else { root() };
    let mut output = BufferedOutput::new(None, false, None);
    PhpcrConsoleDumperHelper::new()
        .get_tree_walker(&mut output, options)
        .traverse(&node, depth, 0)?;
    Ok(Value::from(output.fetch()))
}

#[test]
fn a_dump_of_a_tree_as_php() {
    check("dump", |case| {
        let options = &case[1];
        let flag = |name: &str| options[name].as_bool().unwrap();
        let options = DumperOptions {
            dump_uuids: flag("dump_uuids"),
            ref_format: options["ref_format"].as_str().unwrap().to_owned(),
            show_props: flag("show_props"),
            show_sys_nodes: flag("show_sys_nodes"),
            max_line_length: options["max_line_length"].as_i64().unwrap(),
        };
        dump(&case[0], &options, case[2].as_i64().unwrap())
    });
}

/// PHP calls `getPath()` of the keys of `(array) $node` for one reference,
/// and fails. Here the path of the node is written.
#[test]
fn a_dump_shows_the_paths_of_references() {
    let options = DumperOptions {
        ref_format: "path".to_owned(),
        show_props: true,
        ..DumperOptions::default()
    };
    let dump = dump(&json!("a"), &options, 0).unwrap();
    let dump = dump.as_string().unwrap().to_string_lossy();
    assert_eq!(dump.matches("- path: /target\n").count(), 3, "{dump}");
}

/// `bin/phpcr` has all commands but `phpcr:workspace:list`.
#[test]
fn the_program_has_the_commands() {
    let mut application = application(Arc::new(HelperSet::default())).unwrap();
    for command in commands() {
        let name = command.get_name().unwrap();
        assert_eq!(
            application.has(name).unwrap(),
            name != "phpcr:workspace:list",
            "{name}"
        );
    }
}
