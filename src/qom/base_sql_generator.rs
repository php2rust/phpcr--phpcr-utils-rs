//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/BaseSqlGenerator.php

use std::borrow::Cow;
use std::fmt;

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::PropertyType;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface as constants;

use super::Sql2Generator;
use crate::{ValueConverter, dates};

/// Makes the parts of a query in SQL (JCR 1.0) or SQL2 (JCR 2.0).
///
/// The methods with a body are common to both languages.
pub trait BaseSqlGenerator: fmt::Debug + Send + Sync {
    /// The converter for literal values.
    fn value_converter(&self) -> &ValueConverter;

    /// This generator, when it is one for SQL2 (`instanceof Sql2Generator`).
    fn as_sql2(&self) -> Option<&Sql2Generator> {
        None
    }

    /// `SELECT $columns FROM $source [WHERE $constraint] [ORDER BY
    /// $orderings]`.
    fn eval_query(&self, source: &str, columns: &str, constraint: &str, orderings: &str) -> String {
        let mut sql = format!("SELECT {columns} FROM {source}");
        if !matches!(constraint, "" | "0") {
            sql.push_str(" WHERE ");
            sql.push_str(constraint);
        }
        if !matches!(orderings, "" | "0") {
            sql.push_str(" ORDER BY ");
            sql.push_str(orderings);
        }
        sql
    }

    /// Both constraints.
    fn eval_and(&self, constraint1: &str, constraint2: &str) -> String {
        format!("({constraint1} AND {constraint2})")
    }

    /// One of the constraints.
    fn eval_or(&self, constraint1: &str, constraint2: &str) -> String {
        format!("({constraint1} OR {constraint2})")
    }

    /// The opposite of the constraint.
    fn eval_not(&self, constraint: &str) -> String {
        format!("(NOT {constraint})")
    }

    /// A comparison of two operands.
    fn eval_comparison(&self, operand1: &str, operator: &str, operand2: &str) -> String {
        format!("{operand1} {operator} {operand2}")
    }

    /// The sign for a `JCR_OPERATOR_*` constant; another text stays as it is.
    fn eval_operator(&self, operator: &str) -> String {
        match operator {
            constants::JCR_OPERATOR_EQUAL_TO => "=",
            constants::JCR_OPERATOR_GREATER_THAN => ">",
            constants::JCR_OPERATOR_GREATER_THAN_OR_EQUAL_TO => ">=",
            constants::JCR_OPERATOR_LESS_THAN => "<",
            constants::JCR_OPERATOR_LESS_THAN_OR_EQUAL_TO => "<=",
            constants::JCR_OPERATOR_LIKE => "LIKE",
            constants::JCR_OPERATOR_NOT_EQUAL_TO => "<>",
            operator => operator,
        }
        .to_owned()
    }

    /// The operand in lower case letters.
    fn eval_lower(&self, operand: &str) -> String {
        format!("LOWER({operand})")
    }

    /// The operand in upper case letters.
    fn eval_upper(&self, operand: &str) -> String {
        format!("UPPER({operand})")
    }

    /// The orderings as one list.
    fn eval_orderings(&self, orderings: &[String]) -> String {
        orderings.join(", ")
    }

    /// An operand and its order.
    fn eval_ordering(&self, operand: &str, order: &str) -> String {
        format!("{operand} {order}")
    }

    /// `ASC` or `DESC` for a `JCR_ORDER_*` constant.
    fn eval_order(&self, order: &str) -> String {
        match order {
            constants::JCR_ORDER_ASCENDING => "ASC",
            constants::JCR_ORDER_DESCENDING => "DESC",
            _ => "",
        }
        .to_owned()
    }

    /// A variable of the query.
    fn eval_bind_variable(&self, name: &str) -> String {
        format!("${name}")
    }

    /// The text with a `\` before the characters that have a function in a
    /// full text search.
    fn eval_full_text(&self, text: &str) -> String {
        let mut escaped = String::with_capacity(text.len());
        let mut characters = text.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '!' | '(' | ':' | '^' | '[' | ']' | '{' | '}' | '?' => {
                    escaped.push('\\');
                    escaped.push(character);
                }
                // Upstream looks for \", not for ".
                '\\' if characters.peek() == Some(&'"') => escaped.push_str("\\\\"),
                '\'' => escaped.push_str("''"),
                character => escaped.push(character),
            }
        }
        escaped
    }

    /// A literal value of the query. Only a `\DateTime` is a date.
    ///
    /// # Errors
    ///
    /// PHP's `TypeError` for a value that is not a date and not a scalar.
    fn eval_literal(&self, literal: &Value) -> Result<String, Thrown> {
        let r#type = match literal {
            Value::Bool(value) => {
                let text = if *value { "true" } else { "false" };
                return Ok(self.eval_cast_literal(text, "BOOLEAN"));
            }
            Value::String(text) => {
                return Ok(format!("'{}'", text.to_string_lossy().replace('\'', "''")));
            }
            // `str_replace()` gives an array, which is this text in PHP.
            Value::Array(_) => return Ok("'Array'".to_owned()),
            Value::Int(_) => "LONG",
            Value::Float(_) => "DOUBLE",
            value if dates::date_time(value).is_some() => "DATE",
            value => {
                return Err(Thrown::new(
                    "TypeError",
                    format!(
                        "str_replace(): Argument #3 ($subject) must be of type array|string, \
                         {} given",
                        value.value_name()
                    ),
                    0,
                ));
            }
        };
        let text = self.value_converter().convert_type(
            literal,
            PropertyType::STRING,
            PropertyType::UNDEFINED,
        )?;
        let text = text
            .as_string()
            .map_or_else(Cow::default, |text| text.to_string_lossy());
        Ok(self.eval_cast_literal(&text, r#type))
    }

    /// The literal with its type.
    fn eval_cast_literal(&self, literal: &str, r#type: &str) -> String;

    /// The node type to select from, and its name in the query.
    fn eval_selector(&self, node_type_name: &str, selector_name: Option<&str>) -> String;

    /// A path literal.
    fn eval_path(&self, path: &str) -> String;

    /// The columns of the query; all columns when there are none.
    fn eval_columns(&self, columns: &[String]) -> String;

    /// # Errors
    ///
    /// PHP's `TypeError` when the language needs a property name, and there is
    /// none.
    fn eval_column(
        &self,
        selector_name: &str,
        property_name: Option<&str>,
        column_name: Option<&str>,
    ) -> Result<String, Thrown>;

    /// Whether a node has the property.
    fn eval_property_existence(&self, selector_name: Option<&str>, property_name: &str) -> String;

    /// The value of a property.
    fn eval_property_value(&self, property_name: &str, selector_name: Option<&str>) -> String;

    /// The children of the node at `path`.
    fn eval_child_node(&self, path: &str, selector_name: Option<&str>) -> String;

    /// The descendants of the node at `path`.
    fn eval_descendant_node(&self, path: &str, selector_name: Option<&str>) -> String;

    /// A full text search in one property, or in all of them.
    fn eval_full_text_search(
        &self,
        selector_name: &str,
        search_expression: &str,
        property_name: Option<&str>,
    ) -> String;
}
