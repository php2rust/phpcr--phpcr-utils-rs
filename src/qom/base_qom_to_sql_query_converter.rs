//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/BaseQomToSqlQueryConverter.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::query::qom::{
    ColumnInterface, ComparisonInterface, ConstraintInterface, DynamicOperandInterface,
    FullTextSearchInterface, OperandKind, OrderingInterface, PropertyExistenceInterface,
    PropertyValueInterface, QueryObjectModelInterface, SelectorInterface, SourceInterface,
    StaticOperandInterface,
};

use super::BaseSqlGenerator;

/// What the converters from the query object model to SQL and SQL2 have in
/// common.
pub trait BaseQomToSqlQueryConverter {
    /// The generator for the language.
    fn generator(&self) -> &dyn BaseSqlGenerator;

    /// # Errors
    ///
    /// `InvalidArgumentException` for a source that the language does not have.
    fn convert_source(&self, source: &dyn SourceInterface) -> Result<String, Thrown>;

    /// # Errors
    ///
    /// `NotSupportedConstraintException` or `InvalidArgumentException` for a
    /// constraint that the language does not have.
    fn convert_constraint(&self, constraint: &dyn ConstraintInterface) -> Result<String, Thrown>;

    /// # Errors
    ///
    /// `NotSupportedOperandException` or `InvalidArgumentException` for an
    /// operand that the language does not have.
    fn convert_dynamic_operand(
        &self,
        operand: &dyn DynamicOperandInterface,
    ) -> Result<String, Thrown>;

    /// The query as a text.
    ///
    /// # Errors
    ///
    /// The errors of the other methods.
    fn convert(&self, query: &dyn QueryObjectModelInterface) -> Result<String, Thrown> {
        let columns = self.convert_columns(&query.get_columns())?;
        let source = self.convert_source(&*query.get_source())?;
        let constraint = match query.get_constraint() {
            Some(constraint) => self.convert_constraint(&*constraint)?,
            None => String::new(),
        };
        let orderings = self.convert_orderings(&query.get_orderings())?;
        Ok(self
            .generator()
            .eval_query(&source, &columns, &constraint, &orderings))
    }

    /// Selector.
    fn convert_selector(&self, selector: &dyn SelectorInterface) -> String {
        self.generator().eval_selector(
            selector.get_node_type_name(),
            Some(selector.get_selector_name()),
        )
    }

    /// # Errors
    ///
    /// The errors of the operands.
    fn convert_comparison(&self, comparison: &dyn ComparisonInterface) -> Result<String, Thrown> {
        let operand1 = self.convert_dynamic_operand(&**comparison.get_operand1())?;
        let operand2 = self.convert_static_operand(&**comparison.get_operand2())?;
        let operator = self.generator().eval_operator(comparison.get_operator());
        Ok(self
            .generator()
            .eval_comparison(&operand1, &operator, &operand2))
    }

    /// Property existence.
    fn convert_property_existence(&self, constraint: &dyn PropertyExistenceInterface) -> String {
        self.generator().eval_property_existence(
            Some(constraint.get_selector_name()),
            constraint.get_property_name(),
        )
    }

    /// # Errors
    ///
    /// The errors of the search expression.
    fn convert_full_text_search(
        &self,
        constraint: &dyn FullTextSearchInterface,
    ) -> Result<String, Thrown> {
        let expression = self
            .convert_full_text_search_expression(&**constraint.get_full_text_search_expression())?;
        Ok(self.generator().eval_full_text_search(
            constraint.get_selector_name(),
            &expression,
            constraint.get_property_name(),
        ))
    }

    /// # Errors
    ///
    /// `InvalidArgumentException` for an operand that is not a variable and
    /// not a literal, PHP's `TypeError` for a literal that is not a string.
    fn convert_full_text_search_expression(
        &self,
        expression: &dyn StaticOperandInterface,
    ) -> Result<String, Thrown> {
        match expression.kind() {
            OperandKind::BindVariableValue(variable) => Ok(self
                .generator()
                .eval_bind_variable(variable.get_bind_variable_name())),
            OperandKind::Literal(literal) => match literal.get_literal_value() {
                Value::String(text) => Ok(format!(
                    "'{}'",
                    self.generator().eval_full_text(&text.to_string_lossy())
                )),
                value => Err(Thrown::new(
                    "TypeError",
                    format!(
                        "PHPCR\\Util\\QOM\\BaseSqlGenerator::evalFullText(): Argument #1 \
                         ($string) must be of type string, {} given",
                        value.value_name()
                    ),
                    0,
                )),
            },
            _ => Err(invalid_argument("Unknown full text search expression type")),
        }
    }

    /// # Errors
    ///
    /// `InvalidArgumentException` for an operand that is not a variable and
    /// not a literal.
    fn convert_static_operand(
        &self,
        operand: &dyn StaticOperandInterface,
    ) -> Result<String, Thrown> {
        match operand.kind() {
            OperandKind::BindVariableValue(variable) => Ok(self
                .generator()
                .eval_bind_variable(variable.get_bind_variable_name())),
            OperandKind::Literal(literal) => {
                self.generator().eval_literal(literal.get_literal_value())
            }
            _ => Err(invalid_argument("Invalid operand")),
        }
    }

    /// Property value.
    fn convert_property_value(&self, value: &dyn PropertyValueInterface) -> String {
        self.generator()
            .eval_property_value(value.get_property_name(), Some(value.get_selector_name()))
    }

    /// # Errors
    ///
    /// The errors of the operands.
    fn convert_orderings(
        &self,
        orderings: &[Arc<dyn OrderingInterface>],
    ) -> Result<String, Thrown> {
        let list: Vec<String> = orderings
            .iter()
            .map(|ordering| {
                let order = self.generator().eval_order(ordering.get_order());
                let operand = self.convert_dynamic_operand(&**ordering.get_operand())?;
                Ok(self.generator().eval_ordering(&operand, &order))
            })
            .collect::<Result<_, Thrown>>()?;
        Ok(self.generator().eval_orderings(&list))
    }

    /// A path literal.
    fn convert_path(&self, path: &str) -> String {
        self.generator().eval_path(path)
    }

    /// # Errors
    ///
    /// The errors of [`BaseSqlGenerator::eval_column`].
    fn convert_columns(&self, columns: &[Arc<dyn ColumnInterface>]) -> Result<String, Thrown> {
        let list: Vec<String> = columns
            .iter()
            .map(|column| {
                self.generator().eval_column(
                    column.get_selector_name(),
                    column.get_property_name(),
                    column.get_column_name(),
                )
            })
            .collect::<Result<_, _>>()?;
        Ok(self.generator().eval_columns(&list))
    }
}

pub(super) fn invalid_argument(message: &str) -> Thrown {
    Thrown::new("InvalidArgumentException", message, 0)
}
