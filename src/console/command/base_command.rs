//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Command/BaseCommand.php

use std::any::Any;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::SessionInterface;
use symfony_console::command::command::Command;
use symfony_console::exception::Result;
use symfony_console::helper::question_helper::QuestionHelper;
use symfony_console::input::SuggestedValues;
use symfony_console::input::input_option::Shortcut;

use crate::console::error;
use crate::console::helper::{PhpcrConsoleDumperHelper, PhpcrHelper};

/// The methods that each PHPCR command has: the helpers that it uses, from
/// the helper set of the application.
///
/// They are methods of the console's `Command`; bring the trait into scope to
/// write a command of your own with them.
pub trait BaseCommand {
    /// The session of the [`PhpcrHelper`].
    fn get_phpcr_session(&self) -> Result<Arc<dyn SessionInterface>>;

    /// The helper `phpcr`.
    fn get_phpcr_helper(&self) -> Result<Arc<PhpcrHelper>>;

    /// The helper `phpcr_console_dumper`.
    fn get_phpcr_console_dumper_helper(&self) -> Result<Arc<PhpcrConsoleDumperHelper>>;

    /// The helper `question`.
    fn get_question_helper(&self) -> Result<Arc<QuestionHelper>>;
}

impl BaseCommand for Command {
    fn get_phpcr_session(&self) -> Result<Arc<dyn SessionInterface>> {
        Ok(self.get_phpcr_helper()?.get_session())
    }

    fn get_phpcr_helper(&self) -> Result<Arc<PhpcrHelper>> {
        helper(self, "phpcr", "PhpcrHelper")
    }

    fn get_phpcr_console_dumper_helper(&self) -> Result<Arc<PhpcrConsoleDumperHelper>> {
        helper(self, "phpcr_console_dumper", "PhpcrConsoleDumperHelper")
    }

    fn get_question_helper(&self) -> Result<Arc<QuestionHelper>> {
        helper(self, "question", "QuestionHelper")
    }
}

/// The helper `name`, which must be a `T`.
fn helper<T: Any + Send + Sync>(command: &Command, name: &str, class: &str) -> Result<Arc<T>> {
    let helper: Arc<dyn Any + Send + Sync> = command.get_helper(name)?;
    helper
        .downcast()
        .map_err(|_| error("RuntimeException", format!("{name} must be the {class}")))
}

/// `addOption()` with one shortcut or none.
pub(super) fn add_option(
    command: &mut Command,
    (name, shortcut): (&str, Option<&str>),
    mode: i64,
    description: &str,
    default: Value,
) -> Result<()> {
    command.add_option(
        name,
        shortcut.map_or(Shortcut::None, Shortcut::One),
        Some(mode),
        description,
        default,
        SuggestedValues::None,
    )?;
    Ok(())
}

/// `addArgument()`.
pub(super) fn add_argument(
    command: &mut Command,
    name: &str,
    mode: Option<i64>,
    description: &str,
    default: Value,
) -> Result<()> {
    command.add_argument(name, mode, description, default, SuggestedValues::None)?;
    Ok(())
}
