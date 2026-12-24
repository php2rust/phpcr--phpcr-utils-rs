//! Port of tests/PHPCR/Tests/Util/Console/Command/WorkspaceQueryCommandTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Command/WorkspaceQueryCommandTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Value;
use php2rs_phpcr_phpcr::mocks::MockQuery;
use php2rs_phpcr_phpcr_utils::console::command::WorkspaceQueryCommand;

use crate::console_support::{Mocks, execute_command, query_result};

#[test]
fn testQuery() {
    let mut query = MockQuery::new();
    query
        .expect_get_language()
        .times(1)
        .returning(|| Ok("FOOBAR".to_owned()));
    query
        .expect_execute()
        .times(1)
        .returning(|| Ok(query_result(Vec::new())));
    let query = Arc::new(query);

    let mut mocks = Mocks::default();
    mocks
        .query_manager
        .expect_create_query()
        .times(1)
        .withf(|sql, language| (sql, language) == ("SELECT foo FROM foo", "JCR-SQL2"))
        .returning(move |_, _| Ok(Arc::clone(&query) as _));
    let mut application = mocks.application(WorkspaceQueryCommand::command());
    execute_command(
        &mut application,
        "phpcr:workspace:query",
        &[("query", Value::from("SELECT foo FROM foo"))],
        0,
    );
}
