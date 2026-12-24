//! The commands and helpers for symfony/console.
//!
//! [`application`] gives the `phpcr` command line program (`bin/phpcr`). The commands take
//! the session from the [`PhpcrHelper`](helper::PhpcrHelper) of the helper
//! set.
//!
//! Upstream: none

pub mod command;
pub mod helper;

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};
use symfony_console::application::Application;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::helper::helper_set::HelperSet;

use self::command::{
    NodeDumpCommand, NodeMoveCommand, NodeRemoveCommand, NodeTouchCommand, NodeTypeListCommand,
    NodeTypeRegisterCommand, NodesUpdateCommand, WorkspaceCreateCommand, WorkspaceDeleteCommand,
    WorkspaceExportCommand, WorkspaceImportCommand, WorkspacePurgeCommand, WorkspaceQueryCommand,
};

/// The application of `bin/phpcr`, with the helpers that `cli-config.php`
/// makes in PHP.
///
/// As in PHP, it does not have the
/// [`WorkspaceListCommand`](command::WorkspaceListCommand).
///
/// # Errors
///
/// The errors of `Application::add_command()`.
pub fn application(helper_set: Arc<HelperSet>) -> Result<Application> {
    let mut application = Application::new("PHPCR Command Line Interface", "0.1");
    application.set_catch_exceptions(true);
    application.set_helper_set(helper_set);
    for command in [
        NodeDumpCommand::command()?,
        NodeMoveCommand::command()?,
        NodeRemoveCommand::command()?,
        NodeTouchCommand::command()?,
        NodesUpdateCommand::command()?,
        NodeTypeListCommand::command()?,
        NodeTypeRegisterCommand::command()?,
        WorkspaceCreateCommand::command()?,
        WorkspaceDeleteCommand::command()?,
        WorkspaceExportCommand::command()?,
        WorkspaceImportCommand::command()?,
        WorkspacePurgeCommand::command()?,
        WorkspaceQueryCommand::command()?,
    ] {
        application.add_command(command)?;
    }
    Ok(application)
}

/// An exception of PHP's own class `class`.
fn error(class: &str, message: impl Into<PhpString>) -> ConsoleError {
    ConsoleError::Thrown(Thrown::new(class, message, 0))
}

/// The error of the console as the exception that a visitor gives.
fn into_thrown(error: ConsoleError) -> Thrown {
    match error {
        ConsoleError::Thrown(thrown) => thrown,
        other => Thrown::new(other.class(), other.message(), 0),
    }
}

/// The value as the text that PHP writes for it.
fn text(value: &Value) -> String {
    value
        .to_php_string_or_stringable()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
