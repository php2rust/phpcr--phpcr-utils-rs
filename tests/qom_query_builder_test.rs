//! Port of tests/PHPCR/Tests/Util/QOM/QueryBuilderTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/QOM/QueryBuilderTest.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_phpcr_phpcr::mocks::{
    MockQueryObjectModel, MockQueryObjectModelFactory, MockQueryResult,
};
use php2rs_phpcr_phpcr::query::QueryResultInterface;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_JOIN_TYPE_INNER, JCR_JOIN_TYPE_LEFT_OUTER, JCR_JOIN_TYPE_RIGHT_OUTER,
};
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, DynamicOperandInterface, JoinConditionInterface, SourceInterface,
};
use php2rs_phpcr_phpcr_utils::qom::QueryBuilder;

use crate::qom_support::Part;

fn query_builder(qf: MockQueryObjectModelFactory) -> QueryBuilder {
    QueryBuilder::new(Arc::new(qf))
}

fn dynamic_operand() -> Arc<dyn DynamicOperandInterface> {
    Arc::new(Part::default())
}

fn constraint() -> Arc<dyn ConstraintInterface> {
    Arc::new(Part::default())
}

fn source() -> Arc<dyn SourceInterface> {
    Arc::new(Part::default())
}

fn same_node_join_condition() -> Arc<dyn JoinConditionInterface> {
    Arc::new(Part::default())
}

/// A factory whose `ascending()` and `descending()` expect the operand:
/// `None` for any number of calls.
fn ordering_factory(
    operand: &Arc<dyn DynamicOperandInterface>,
    ascending: Option<usize>,
    descending: Option<usize>,
) -> MockQueryObjectModelFactory {
    let mut qf = MockQueryObjectModelFactory::new();
    let expected = Arc::clone(operand);
    let expectation = qf
        .expect_ascending()
        .withf(move |operand| Arc::ptr_eq(operand, &expected))
        .returning(|_| Ok(Arc::new(Part::default())));
    if let Some(times) = ascending {
        expectation.times(times);
    }
    let expected = Arc::clone(operand);
    let expectation = qf
        .expect_descending()
        .withf(move |operand| Arc::ptr_eq(operand, &expected))
        .returning(|_| Ok(Arc::new(Part::default())));
    if let Some(times) = descending {
        expectation.times(times);
    }
    qf
}

#[test]
fn testSetFirstResult() {
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    qb.set_first_result(15);
    assert_eq!(qb.get_first_result(), 15);
}

#[test]
fn testSetMaxResults() {
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    qb.set_max_results(15);
    assert_eq!(qb.get_max_results(), 15);
}

#[test]
fn testAddOrderBy() {
    let operand = dynamic_operand();
    let mut qb = query_builder(ordering_factory(&operand, None, None));
    qb.add_order_by(&operand, "ASC").unwrap();
    qb.add_order_by(&operand, "DESC").unwrap();
    assert_eq!(qb.get_orderings().len(), 2);
}

#[test]
fn testAddOrderByLowercase() {
    let operand = dynamic_operand();
    let mut qb = query_builder(ordering_factory(&operand, None, None));
    qb.add_order_by(&operand, "asc").unwrap();
    qb.add_order_by(&operand, "desc").unwrap();
    assert_eq!(qb.get_orderings().len(), 2);
}

#[test]
fn testAddOrderByInvalid() {
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    let thrown = qb.add_order_by(&dynamic_operand(), "FOO").unwrap_err();
    assert_eq!(thrown.class, "InvalidArgumentException");
}

#[test]
fn testOrderBy() {
    let operand = dynamic_operand();
    let mut qb = query_builder(ordering_factory(&operand, None, None));
    qb.order_by(&operand, "ASC").unwrap();
    qb.order_by(&operand, "ASC").unwrap();
    assert_eq!(qb.get_orderings().len(), 1);
}

#[test]
fn testOrderAscending() {
    let operand = dynamic_operand();
    let mut qb = query_builder(ordering_factory(&operand, Some(1), Some(0)));
    qb.add_order_by(&operand, "ASC").unwrap();
}

#[test]
fn testOrderDescending() {
    let operand = dynamic_operand();
    let mut qb = query_builder(ordering_factory(&operand, Some(0), Some(1)));
    qb.add_order_by(&operand, "DESC").unwrap();
}

/// Rust has no default arguments: the caller writes the `ASC` of PHP.
#[test]
fn testOrderAscendingIsDefault() {
    let operand = dynamic_operand();
    let mut qb = query_builder(ordering_factory(&operand, Some(1), Some(0)));
    qb.add_order_by(&operand, "ASC").unwrap();
}

#[test]
fn testWhere() {
    let constraint = constraint();
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    qb.r#where(Arc::clone(&constraint));
    assert!(Arc::ptr_eq(&constraint, qb.get_constraint().unwrap()));
}

#[test]
fn testAndWhere() {
    let mut qf = MockQueryObjectModelFactory::new();
    qf.expect_and_constraint()
        .times(1)
        .returning(|_, _| Ok(Arc::new(Part::default())));
    let mut qb = query_builder(qf);
    qb.r#where(constraint());
    qb.and_where(constraint()).unwrap();
}

#[test]
fn testOrWhere() {
    let mut qf = MockQueryObjectModelFactory::new();
    qf.expect_or_constraint()
        .times(1)
        .returning(|_, _| Ok(Arc::new(Part::default())));
    let mut qb = query_builder(qf);
    qb.r#where(constraint());
    qb.or_where(constraint()).unwrap();
}

fn column_factory() -> MockQueryObjectModelFactory {
    let mut qf = MockQueryObjectModelFactory::new();
    qf.expect_column()
        .returning(|_, _, _| Ok(Arc::new(Part::default())));
    qf
}

#[test]
fn testSelect() {
    let mut qb = query_builder(column_factory());
    assert_eq!(qb.get_columns().len(), 0);
    qb.select("selectorName", "propertyName", Some("columnName"))
        .unwrap();
    assert_eq!(qb.get_columns().len(), 1);
    qb.select("selectorName", "propertyName", Some("columnName"))
        .unwrap();
    assert_eq!(qb.get_columns().len(), 1);
}

#[test]
fn testAddSelect() {
    let mut qb = query_builder(column_factory());
    assert_eq!(qb.get_columns().len(), 0);
    qb.add_select("selectorName", "propertyName", Some("columnName"))
        .unwrap();
    assert_eq!(qb.get_columns().len(), 1);
    qb.add_select("selectorName", "propertyName", Some("columnName"))
        .unwrap();
    assert_eq!(qb.get_columns().len(), 2);
}

#[test]
fn testFrom() {
    let source = source();
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    qb.from(Arc::clone(&source));
    assert!(Arc::ptr_eq(&source, qb.get_source().unwrap()));
}

#[test]
fn testInvalidJoin() {
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    let thrown = qb.join(&source(), &same_node_join_condition()).unwrap_err();
    assert_eq!(thrown.class, "RuntimeException");
}

/// A builder that has `source1`, and expects one `join()` of the two sources
/// with the type.
fn join_builder(
    source2: &Arc<dyn SourceInterface>,
    join_type: &'static str,
    join_condition: &Arc<dyn JoinConditionInterface>,
) -> QueryBuilder {
    let source1 = source();
    let expected = (
        Arc::clone(&source1),
        Arc::clone(source2),
        Arc::clone(join_condition),
    );
    let mut qf = MockQueryObjectModelFactory::new();
    qf.expect_join()
        .times(1)
        .withf(move |left, right, r#type, condition| {
            Arc::ptr_eq(left, &expected.0)
                && Arc::ptr_eq(right, &expected.1)
                && r#type == join_type
                && Arc::ptr_eq(condition, &expected.2)
        })
        .returning(|_, _, _, _| Ok(Arc::new(Part::default())));
    let mut qb = query_builder(qf);
    qb.from(source1);
    qb
}

#[test]
fn testJoin() {
    let source2 = source();
    let join_condition = same_node_join_condition();
    let mut qb = join_builder(&source2, JCR_JOIN_TYPE_INNER, &join_condition);
    qb.join(&source2, &join_condition).unwrap();
}

#[test]
fn testRightJoin() {
    let source2 = source();
    let join_condition = same_node_join_condition();
    let mut qb = join_builder(&source2, JCR_JOIN_TYPE_RIGHT_OUTER, &join_condition);
    qb.right_join(&source2, &join_condition).unwrap();
}

#[test]
fn testLeftJoin() {
    let source2 = source();
    let join_condition = same_node_join_condition();
    let mut qb = join_builder(&source2, JCR_JOIN_TYPE_LEFT_OUTER, &join_condition);
    qb.left_join(&source2, &join_condition).unwrap();
}

/// A factory whose `createQuery()` gives the query, once.
fn query_factory(query: MockQueryObjectModel) -> MockQueryObjectModelFactory {
    let mut qf = MockQueryObjectModelFactory::new();
    qf.expect_create_query()
        .times(1)
        .return_once(move |_, _, _, _| Ok(Arc::new(query)));
    qf
}

#[test]
fn testGetQuery() {
    let mut qb = query_builder(query_factory(MockQueryObjectModel::new()));
    qb.from(source());
    qb.r#where(constraint());
    qb.get_query().unwrap();
}

#[test]
fn testGetQueryWithOffsetAndLimit() {
    let mut query = MockQueryObjectModel::new();
    query.expect_set_offset().times(1).returning(|_| Ok(()));
    query.expect_set_limit().times(1).returning(|_| Ok(()));
    let mut qb = query_builder(query_factory(query));
    qb.from(source());
    qb.r#where(constraint());
    qb.set_first_result(13);
    qb.set_max_results(42);
    qb.get_query().unwrap();
}

#[test]
fn testSetParameter() {
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    qb.set_parameter("key", "value");
    assert_eq!(qb.get_parameter("key"), Some(&Value::from("value")));
}

#[test]
fn testSetParameters() {
    let mut params = PhpArray::new();
    params.insert("key1", Value::from("value1"));
    params.insert("key2", Value::from("value2"));
    let mut qb = query_builder(MockQueryObjectModelFactory::new());
    qb.set_parameters(params);
    assert_eq!(qb.get_parameters().len(), 2);
}

#[test]
fn testExecute() {
    let source = source();
    let constraint = constraint();
    let result: Arc<dyn QueryResultInterface> = Arc::new(MockQueryResult::new());

    let mut query = MockQueryObjectModel::new();
    let expected = Arc::clone(&result);
    query
        .expect_execute()
        .times(1)
        .returning(move || Ok(Arc::clone(&expected)));
    query.expect_bind_value().times(1).returning(|_, _| Ok(()));
    query.expect_set_offset().returning(|_| Ok(()));
    query.expect_set_limit().returning(|_| Ok(()));

    let mut qf = MockQueryObjectModelFactory::new();
    let expected = (Arc::clone(&source), Arc::clone(&constraint));
    qf.expect_create_query()
        .times(1)
        .withf(move |source, constraint, orderings, columns| {
            Arc::ptr_eq(source, &expected.0)
                && constraint.is_some_and(|constraint| Arc::ptr_eq(constraint, &expected.1))
                && orderings.is_empty()
                && columns.is_empty()
        })
        .return_once(move |_, _, _, _| Ok(Arc::new(query)));

    let actual = query_builder(qf)
        .from(source)
        .r#where(constraint)
        .set_first_result(10)
        .set_max_results(10)
        .set_parameter("Key", "value")
        .execute()
        .unwrap();
    assert!(Arc::ptr_eq(&result, &actual));
}
