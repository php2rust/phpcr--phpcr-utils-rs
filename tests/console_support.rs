//! Port of tests/PHPCR/Tests/Util/Console/Command/BaseCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/BaseCommandTest.php

use std::ops::RangeInclusive;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_phpcr_phpcr::mocks::{
    MockNode, MockQueryManager, MockQueryResult, MockRepository, MockRow, MockSession,
    MockWorkspace,
};
use php2rs_phpcr_phpcr::query::{QueryResultInterface, RowInterface};
use php2rs_phpcr_phpcr::{NodeInterface, SessionInterface, items};
use php2rs_phpcr_phpcr_utils::console::helper::{PhpcrConsoleDumperHelper, PhpcrHelper};
use symfony_console::application::Application;
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::helper::helper_set::HelperSet;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};

/// Any number of calls: PHPUnit's `method()` without `expects()`.
pub const ANY: RangeInclusive<usize> = 0..=1000;

/// `$this->once()`.
pub const ONCE: RangeInclusive<usize> = 1..=1;

/// The mocks of `BaseCommandTest`. A test adds its expectations, then makes
/// the application.
pub struct Mocks {
    pub session: MockSession,
    pub workspace: MockWorkspace,
    pub repository: MockRepository,
    pub query_manager: MockQueryManager,
    /// How often `$session->getWorkspace()` is called.
    pub get_workspace: RangeInclusive<usize>,
    /// How often `$session->getRepository()` is called.
    pub get_repository: RangeInclusive<usize>,
    pub dumper_helper: PhpcrConsoleDumperHelper,
}

impl Default for Mocks {
    fn default() -> Self {
        let mut workspace = MockWorkspace::new();
        workspace
            .expect_get_name()
            .returning(|| Ok("test".to_owned()));
        let mut query_manager = MockQueryManager::new();
        query_manager
            .expect_get_supported_query_languages()
            .returning(|| Ok(vec!["JCR-SQL2".to_owned()]));
        Self {
            session: MockSession::new(),
            workspace,
            repository: MockRepository::new(),
            query_manager,
            get_workspace: ANY,
            get_repository: ANY,
            dumper_helper: PhpcrConsoleDumperHelper::new(),
        }
    }
}

impl Mocks {
    /// `$repository->getDescriptor($option)` gives `true`.
    pub fn supports(&mut self, option: &'static str, times: RangeInclusive<usize>) {
        self.repository
            .expect_get_descriptor()
            .times(times)
            .withf(move |key| key == option)
            .returning(|_| Ok(Value::Bool(true)));
    }

    /// The application with the command.
    pub fn application(self, command: Result<Command>) -> Application {
        self.application_with(command, PhpcrHelper::new)
    }

    /// [`application`](Self::application), with another helper.
    pub fn application_with(
        self,
        command: Result<Command>,
        helper: impl FnOnce(Arc<dyn SessionInterface>) -> PhpcrHelper,
    ) -> Application {
        let Self {
            mut session,
            mut workspace,
            repository,
            query_manager,
            ..
        } = self;
        let query_manager = Arc::new(query_manager);
        workspace
            .expect_get_query_manager()
            .returning(move || Ok(Arc::clone(&query_manager) as _));
        let workspace = Arc::new(workspace);
        session
            .expect_get_workspace()
            .times(self.get_workspace)
            .returning(move || Ok(Arc::clone(&workspace) as _));
        let repository = Arc::new(repository);
        session
            .expect_get_repository()
            .times(self.get_repository)
            .returning(move || Ok(Arc::clone(&repository) as _));

        let mut application = Application::default();
        application.set_helper_set(Arc::new(HelperSet::new(vec![
            (
                Some("phpcr".to_owned()),
                Arc::new(helper(Arc::new(session))),
            ),
            (
                Some("phpcr_console_dumper".to_owned()),
                Arc::new(self.dumper_helper),
            ),
        ])));
        application.add_command(command.unwrap()).unwrap();
        application
    }
}

/// `$session->save()`, which a mock of PHPUnit permits without a word.
pub fn permit_save(session: &mut MockSession) {
    session.expect_save().returning(|| Ok(()));
}

/// The arguments of a command.
fn arguments(name: &str, arguments: &[(&str, Value)]) -> PhpArray {
    let mut input = PhpArray::new();
    input.insert("command", Value::from(name));
    for (name, value) in arguments {
        input.insert(*name, value.clone());
    }
    input
}

/// `executeCommand()`: the display of the command, which must give `status`.
#[track_caller]
pub fn execute_command(
    application: &mut Application,
    name: &str,
    input: &[(&str, Value)],
    status: i64,
) -> String {
    let mut tester = CommandTester::new(application.find(name).unwrap());
    let result = tester
        .execute(arguments(name, input), ExecuteOptions::default())
        .unwrap();
    let display = tester.get_display(false).unwrap();
    assert_eq!(result, status, "{display}");
    assert_eq!(tester.get_status_code().unwrap(), status);
    display.replace("\r\n", "\n")
}

/// `executeCommand()` with `expectException()`.
#[track_caller]
pub fn execute_command_error(
    application: &mut Application,
    name: &str,
    input: &[(&str, Value)],
) -> ConsoleError {
    CommandTester::new(application.find(name).unwrap())
        .execute(arguments(name, input), ExecuteOptions::default())
        .unwrap_err()
}

/// A list of texts as the value of an option.
pub fn list(values: &[&str]) -> Value {
    Value::Array(PhpArray::list(values.iter().copied().map(Value::from)))
}

/// The result of a query: one row for each node.
pub fn query_result(nodes: Vec<MockNode>) -> Arc<dyn QueryResultInterface> {
    let rows: Vec<Arc<dyn RowInterface>> = nodes
        .into_iter()
        .map(|node| {
            let node: Arc<dyn NodeInterface> = Arc::new(node);
            let mut row = MockRow::new();
            row.expect_get_node()
                .returning(move |_| Ok(Some(Arc::clone(&node))));
            row.expect_get_path().returning(|_| Ok(None));
            Arc::new(row) as _
        })
        .collect();
    let mut result = MockQueryResult::new();
    result
        .expect_get_iterator()
        .returning(move || Ok(items(rows.clone())));
    Arc::new(result)
}
