//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/QueryBuilder.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::query::qom::{
    ColumnInterface, ConstraintInterface, DynamicOperandInterface, JoinConditionInterface,
    OrderingInterface, QueryObjectModelFactoryInterface, QueryObjectModelInterface,
    SourceInterface, query_object_model_constants_interface as constants,
};
use php2rs_phpcr_phpcr::query::{QueryResultInterface, query_interface};

use super::Sql2ToQomQueryConverter;

/// A query for [`QueryBuilder::set_from_query`].
#[derive(Debug, Clone)]
pub enum Statement {
    /// The text of a query.
    Text(String),
    /// A query object model.
    Model(Arc<dyn QueryObjectModelInterface>),
}

impl From<&str> for Statement {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<Arc<dyn QueryObjectModelInterface>> for Statement {
    fn from(model: Arc<dyn QueryObjectModelInterface>) -> Self {
        Self::Model(model)
    }
}

/// Builds a query step by step, on top of the factory for the query object
/// model.
#[derive(Debug)]
pub struct QueryBuilder {
    qom_factory: Arc<dyn QueryObjectModelFactoryInterface>,
    /// Whether a part changed after the query was made.
    dirty: bool,
    first_result: i64,
    max_results: i64,
    orderings: Vec<Arc<dyn OrderingInterface>>,
    constraint: Option<Arc<dyn ConstraintInterface>>,
    columns: Vec<Arc<dyn ColumnInterface>>,
    source: Option<Arc<dyn SourceInterface>>,
    query: Option<Arc<dyn QueryObjectModelInterface>>,
    params: PhpArray,
}

impl QueryBuilder {
    /// An empty query.
    pub fn new(qom_factory: Arc<dyn QueryObjectModelFactoryInterface>) -> Self {
        Self {
            qom_factory,
            dirty: false,
            first_result: 0,
            max_results: 0,
            orderings: Vec::new(),
            constraint: None,
            columns: Vec::new(),
            source: None,
            query: None,
            params: PhpArray::new(),
        }
    }

    /// Take the source, the constraint, the orderings and the columns of a
    /// query: a text in SQL2, or a query object model.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for a text with errors,
    /// `InvalidArgumentException` for a text in another language.
    pub fn set_from_query(
        &mut self,
        statement: impl Into<Statement>,
        query_language: &str,
    ) -> Result<&mut Self, Thrown> {
        let model = match statement.into() {
            Statement::Text(text) if query_language == query_interface::JCR_SQL2 => {
                Sql2ToQomQueryConverter::new(Arc::clone(&self.qom_factory), None).parse(&text)?
            }
            Statement::Text(_) => {
                return Err(Thrown::new(
                    "InvalidArgumentException",
                    format!("Language '{query_language}' not supported"),
                    0,
                ));
            }
            Statement::Model(_) if query_language == query_interface::JCR_SQL2 => {
                return Err(Thrown::new(
                    "TypeError",
                    "PHPCR\\Util\\QOM\\Sql2Scanner::__construct(): Argument #1 ($sql2) must \
                     be of type string, PHPCR\\Query\\QOM\\QueryObjectModelInterface given",
                    0,
                ));
            }
            Statement::Model(model) => model,
        };
        self.dirty = true;
        self.source = Some(model.get_source());
        self.constraint = model.get_constraint();
        self.orderings = model.get_orderings();
        self.columns = model.get_columns();
        Ok(self)
    }

    /// The factory, to make the parts of the query.
    pub fn get_qom_factory(&self) -> &Arc<dyn QueryObjectModelFactoryInterface> {
        &self.qom_factory
    }

    /// Short for [`get_qom_factory`](Self::get_qom_factory).
    pub fn qomf(&self) -> &Arc<dyn QueryObjectModelFactoryInterface> {
        self.get_qom_factory()
    }

    /// Set the position of the first result.
    pub const fn set_first_result(&mut self, first_result: i64) -> &mut Self {
        self.first_result = first_result;
        self
    }

    /// The position of the first result; 0 when it is not set.
    pub const fn get_first_result(&self) -> i64 {
        self.first_result
    }

    /// Set the maximum number of results.
    pub const fn set_max_results(&mut self, max_results: i64) -> &mut Self {
        self.max_results = max_results;
        self
    }

    /// The maximum number of results; 0 when it is not set.
    pub const fn get_max_results(&self) -> i64 {
        self.max_results
    }

    /// The orderings.
    pub fn get_orderings(&self) -> &[Arc<dyn OrderingInterface>] {
        &self.orderings
    }

    /// Add an ordering. `order` is `ASC` or `DESC`, in any case.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for another order.
    pub fn add_order_by(
        &mut self,
        sort: &Arc<dyn DynamicOperandInterface>,
        order: &str,
    ) -> Result<&mut Self, Thrown> {
        let descending = order.eq_ignore_ascii_case("DESC");
        if !descending && !order.eq_ignore_ascii_case("ASC") {
            return Err(Thrown::new(
                "InvalidArgumentException",
                "Order must be one of \"ASC\" or \"DESC\"",
                0,
            ));
        }
        self.dirty = true;
        let ordering = if descending {
            self.qom_factory.descending(sort)?
        } else {
            self.qom_factory.ascending(sort)?
        };
        self.orderings.push(ordering);
        Ok(self)
    }

    /// Set the ordering, in place of the orderings that are there.
    ///
    /// # Errors
    ///
    /// As [`add_order_by`](Self::add_order_by).
    pub fn order_by(
        &mut self,
        sort: &Arc<dyn DynamicOperandInterface>,
        order: &str,
    ) -> Result<&mut Self, Thrown> {
        self.orderings.clear();
        self.add_order_by(sort, order)
    }

    /// Set the constraint, in place of the one that is there.
    pub fn r#where(&mut self, constraint: Arc<dyn ConstraintInterface>) -> &mut Self {
        self.dirty = true;
        self.constraint = Some(constraint);
        self
    }

    /// The constraint.
    pub const fn get_constraint(&self) -> Option<&Arc<dyn ConstraintInterface>> {
        self.constraint.as_ref()
    }

    /// Add a constraint: the result must agree with both.
    ///
    /// # Errors
    ///
    /// The errors of the factory.
    pub fn and_where(
        &mut self,
        constraint: Arc<dyn ConstraintInterface>,
    ) -> Result<&mut Self, Thrown> {
        self.dirty = true;
        self.constraint = Some(match &self.constraint {
            Some(first) => self.qom_factory.and_constraint(first, &constraint)?,
            None => constraint,
        });
        Ok(self)
    }

    /// Add a constraint: the result must agree with one of them.
    ///
    /// # Errors
    ///
    /// The errors of the factory.
    pub fn or_where(
        &mut self,
        constraint: Arc<dyn ConstraintInterface>,
    ) -> Result<&mut Self, Thrown> {
        self.dirty = true;
        self.constraint = Some(match &self.constraint {
            Some(first) => self.qom_factory.or_constraint(first, &constraint)?,
            None => constraint,
        });
        Ok(self)
    }

    /// The columns.
    pub fn get_columns(&self) -> &[Arc<dyn ColumnInterface>] {
        &self.columns
    }

    /// Set the columns, in place of the ones that are there. As upstream,
    /// this alone does not make a new query.
    pub fn set_columns(&mut self, columns: Vec<Arc<dyn ColumnInterface>>) -> &mut Self {
        self.columns = columns;
        self
    }

    /// Select one property, in place of the columns that are there.
    ///
    /// # Errors
    ///
    /// The errors of the factory.
    pub fn select(
        &mut self,
        selector_name: &str,
        property_name: &str,
        column_name: Option<&str>,
    ) -> Result<&mut Self, Thrown> {
        self.columns.clear();
        self.add_select(selector_name, property_name, column_name)
    }

    /// Select one more property.
    ///
    /// # Errors
    ///
    /// The errors of the factory.
    pub fn add_select(
        &mut self,
        selector_name: &str,
        property_name: &str,
        column_name: Option<&str>,
    ) -> Result<&mut Self, Thrown> {
        self.dirty = true;
        let column = self
            .qom_factory
            .column(selector_name, Some(property_name), column_name)?;
        self.columns.push(column);
        Ok(self)
    }

    /// Set the source, in place of the one that is there.
    pub fn from(&mut self, source: Arc<dyn SourceInterface>) -> &mut Self {
        self.dirty = true;
        self.source = Some(source);
        self
    }

    /// The source.
    pub const fn get_source(&self) -> Option<&Arc<dyn SourceInterface>> {
        self.source.as_ref()
    }

    /// The same as [`inner_join`](Self::inner_join).
    ///
    /// # Errors
    ///
    /// `RuntimeException` when there is no source.
    pub fn join(
        &mut self,
        right_source: &Arc<dyn SourceInterface>,
        join_condition: &Arc<dyn JoinConditionInterface>,
    ) -> Result<&mut Self, Thrown> {
        self.inner_join(right_source, join_condition)
    }

    /// # Errors
    ///
    /// `RuntimeException` when there is no source.
    pub fn inner_join(
        &mut self,
        right_source: &Arc<dyn SourceInterface>,
        join_condition: &Arc<dyn JoinConditionInterface>,
    ) -> Result<&mut Self, Thrown> {
        self.join_with_type(right_source, constants::JCR_JOIN_TYPE_INNER, join_condition)
    }

    /// # Errors
    ///
    /// `RuntimeException` when there is no source.
    pub fn left_join(
        &mut self,
        right_source: &Arc<dyn SourceInterface>,
        join_condition: &Arc<dyn JoinConditionInterface>,
    ) -> Result<&mut Self, Thrown> {
        self.join_with_type(
            right_source,
            constants::JCR_JOIN_TYPE_LEFT_OUTER,
            join_condition,
        )
    }

    /// # Errors
    ///
    /// `RuntimeException` when there is no source.
    pub fn right_join(
        &mut self,
        right_source: &Arc<dyn SourceInterface>,
        join_condition: &Arc<dyn JoinConditionInterface>,
    ) -> Result<&mut Self, Thrown> {
        self.join_with_type(
            right_source,
            constants::JCR_JOIN_TYPE_RIGHT_OUTER,
            join_condition,
        )
    }

    /// Join the source and `right_source`. `join_type` is one of the
    /// `JCR_JOIN_TYPE_*` constants.
    ///
    /// # Errors
    ///
    /// `RuntimeException` when there is no source.
    pub fn join_with_type(
        &mut self,
        right_source: &Arc<dyn SourceInterface>,
        join_type: &str,
        join_condition: &Arc<dyn JoinConditionInterface>,
    ) -> Result<&mut Self, Thrown> {
        let Some(source) = &self.source else {
            return Err(Thrown::new(
                "RuntimeException",
                "Cannot perform a join without a previous call to from",
                0,
            ));
        };
        self.dirty = true;
        self.source =
            Some(
                self.qom_factory
                    .join(source, right_source, join_type, join_condition)?,
            );
        Ok(self)
    }

    /// The query object model of the parts. It is the same object until a
    /// part changes.
    ///
    /// # Errors
    ///
    /// The errors of the factory; PHP's `TypeError` when there is no source.
    pub fn get_query(&mut self) -> Result<Arc<dyn QueryObjectModelInterface>, Thrown> {
        if let Some(query) = &self.query
            && !self.dirty
        {
            return Ok(Arc::clone(query));
        }
        self.dirty = false;
        let Some(source) = &self.source else {
            return Err(Thrown::new(
                "TypeError",
                "PHPCR\\Query\\QOM\\QueryObjectModelFactoryInterface::createQuery(): Argument \
                 #1 ($source) must be of type PHPCR\\Query\\QOM\\SourceInterface, null given",
                0,
            ));
        };
        let query = self.qom_factory.create_query(
            source,
            self.constraint.as_ref(),
            &self.orderings,
            &self.columns,
        )?;
        self.query = Some(Arc::clone(&query));
        if self.first_result != 0 {
            query.set_offset(self.first_result)?;
        }
        if self.max_results != 0 {
            query.set_limit(self.max_results)?;
        }
        Ok(query)
    }

    /// Bind the parameters and execute the query.
    ///
    /// # Errors
    ///
    /// The errors of [`get_query`](Self::get_query) and of the query.
    pub fn execute(&mut self) -> Result<Arc<dyn QueryResultInterface>, Thrown> {
        let query = self.get_query()?;
        for (key, value) in self.params.iter() {
            query.bind_value(&String::from_utf8_lossy(&key.bytes()), value)?;
        }
        query.execute()
    }

    /// Set the value of a variable in the query.
    pub fn set_parameter(&mut self, name: &str, value: impl Into<Value>) -> &mut Self {
        self.params.insert(name, value.into());
        self
    }

    /// The value of a variable; `None` when it is not set, or null.
    pub fn get_parameter(&self, name: &str) -> Option<&Value> {
        self.params
            .get(&Key::from(name))
            .filter(|value| !matches!(value, Value::Null))
    }

    /// Set all variables, in place of the ones that are there.
    pub fn set_parameters(&mut self, params: PhpArray) -> &mut Self {
        self.params = params;
        self
    }

    /// The parameters.
    pub const fn get_parameters(&self) -> &PhpArray {
        &self.params
    }
}
