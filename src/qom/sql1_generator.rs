//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/Sql1Generator.php

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{Thrown, Value};

use super::BaseSqlGenerator;
use crate::ValueConverter;

/// Makes queries in SQL, the query language of JCR 1.0.
///
/// This language has no selectors: the methods ignore the selector name.
#[derive(Debug, Clone, Default)]
pub struct Sql1Generator {
    value_converter: ValueConverter,
}

impl Sql1Generator {
    /// A generator that converts literals with `value_converter`.
    pub const fn new(value_converter: ValueConverter) -> Self {
        Self { value_converter }
    }

    /// The pattern for the descendants of the node at `path`.
    fn path_for_descendant_query(path: &str) -> String {
        if path == "/" {
            return "/%".to_owned();
        }
        let path = path.trim_matches(['"', '\'', '/']);
        format!("/{}[%]/%", path.replace('/', "[%]/"))
    }
}

impl BaseSqlGenerator for Sql1Generator {
    fn value_converter(&self) -> &ValueConverter {
        &self.value_converter
    }

    fn eval_cast_literal(&self, literal: &str, r#type: &str) -> String {
        match r#type {
            "DATE" => format!("TIMESTAMP '{literal}'"),
            "LONG" => literal.to_owned(),
            "DOUBLE" => {
                let value = Value::from(literal);
                if loose_equals(&Value::Int(to_int(&value)), &value) {
                    format!("{literal}.0")
                } else {
                    literal.to_owned()
                }
            }
            _ => format!("'{literal}'"),
        }
    }

    fn eval_selector(&self, node_type_name: &str, _selector_name: Option<&str>) -> String {
        node_type_name.to_owned()
    }

    fn eval_path(&self, path: &str) -> String {
        path.to_owned()
    }

    fn eval_columns(&self, columns: &[String]) -> String {
        if columns.is_empty() {
            "s".to_owned()
        } else {
            columns.join(", ")
        }
    }

    fn eval_column(
        &self,
        _selector_name: &str,
        property_name: Option<&str>,
        _column_name: Option<&str>,
    ) -> Result<String, Thrown> {
        property_name.map(str::to_owned).ok_or_else(|| {
            Thrown::new(
                "TypeError",
                "PHPCR\\Util\\QOM\\Sql1Generator::evalColumn(): Return value must be of type \
                 string, null returned",
                0,
            )
        })
    }

    fn eval_property_existence(&self, _selector_name: Option<&str>, property_name: &str) -> String {
        format!("{property_name} IS NOT NULL")
    }

    fn eval_property_value(&self, property_name: &str, _selector_name: Option<&str>) -> String {
        property_name.to_owned()
    }

    fn eval_child_node(&self, path: &str, _selector_name: Option<&str>) -> String {
        let path = Self::path_for_descendant_query(path);
        format!("jcr:path LIKE '{path}' AND NOT jcr:path LIKE '{path}/%'")
    }

    fn eval_descendant_node(&self, path: &str, _selector_name: Option<&str>) -> String {
        let path = Self::path_for_descendant_query(path);
        format!("jcr:path LIKE '{path}'")
    }

    fn eval_full_text_search(
        &self,
        _selector_name: &str,
        search_expression: &str,
        property_name: Option<&str>,
    ) -> String {
        let property_name = property_name
            .filter(|name| !matches!(*name, "" | "0"))
            .unwrap_or("*");
        format!("CONTAINS({property_name}, {search_expression})")
    }
}
