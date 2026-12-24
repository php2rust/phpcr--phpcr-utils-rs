//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/Sql2Generator.php

use std::borrow::Cow;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface as constants;

use super::BaseSqlGenerator;
use crate::ValueConverter;

/// Makes queries in SQL2, the query language of JCR 2.0.
#[derive(Debug, Clone, Default)]
pub struct Sql2Generator {
    value_converter: ValueConverter,
}

#[expect(clippy::unused_self, reason = "methods in PHP")]
impl Sql2Generator {
    /// A generator that converts literals with `value_converter`.
    pub const fn new(value_converter: ValueConverter) -> Self {
        Self { value_converter }
    }

    /// `join_type` is a result of [`eval_join_type`](Self::eval_join_type).
    pub fn eval_join(
        &self,
        left: &str,
        right: &str,
        join_condition: &str,
        join_type: &str,
    ) -> String {
        format!("{left} {join_type}JOIN {right} ON {join_condition}")
    }

    /// The words for a `JCR_JOIN_TYPE_*` constant, with a space at the end;
    /// another text stays as it is.
    pub fn eval_join_type(&self, join_type: &str) -> String {
        match join_type {
            constants::JCR_JOIN_TYPE_INNER => "INNER ",
            constants::JCR_JOIN_TYPE_LEFT_OUTER => "LEFT OUTER ",
            constants::JCR_JOIN_TYPE_RIGHT_OUTER => "RIGHT OUTER ",
            join_type => join_type,
        }
        .to_owned()
    }

    /// A join on equal property values.
    pub fn eval_equi_join_condition(
        &self,
        selector1_name: &str,
        property1_name: &str,
        selector2_name: &str,
        property2_name: &str,
    ) -> String {
        format!(
            "{}={}",
            self.eval_property_value(property1_name, Some(selector1_name)),
            self.eval_property_value(property2_name, Some(selector2_name))
        )
    }

    /// A join on the same node.
    pub fn eval_same_node_join_condition(
        &self,
        selector1_name: &str,
        selector2_name: &str,
        selector2_path: Option<&str>,
    ) -> String {
        let (selector1, selector2) = (brackets(selector1_name), brackets(selector2_name));
        selector2_path.map_or_else(
            || format!("ISSAMENODE({selector1}, {selector2})"),
            |path| format!("ISSAMENODE({selector1}, {selector2}, {path})"),
        )
    }

    /// A join of children and parents.
    pub fn eval_child_node_join_condition(
        &self,
        child_selector_name: &str,
        parent_selector_name: &str,
    ) -> String {
        format!(
            "ISCHILDNODE({}, {})",
            brackets(child_selector_name),
            brackets(parent_selector_name)
        )
    }

    /// A join of descendants and ancestors.
    pub fn eval_descendant_node_join_condition(
        &self,
        descendant_selector_name: &str,
        ancestor_selector_name: &str,
    ) -> String {
        format!(
            "ISDESCENDANTNODE({}, {})",
            brackets(descendant_selector_name),
            brackets(ancestor_selector_name)
        )
    }

    /// The node at `path`.
    pub fn eval_same_node(&self, path: &str, selector_name: Option<&str>) -> String {
        path_function("ISSAMENODE", path, selector_name)
    }

    /// The length of a property value.
    pub fn eval_length(&self, property_value: &str) -> String {
        format!("LENGTH({property_value})")
    }

    /// The name of the node.
    pub fn eval_node_name(&self, selector_name: Option<&str>) -> String {
        format!("NAME({})", selector_name.unwrap_or_default())
    }

    /// The name of the node without its prefix.
    pub fn eval_node_local_name(&self, selector_name: Option<&str>) -> String {
        format!("LOCALNAME({})", selector_name.unwrap_or_default())
    }

    /// The score of the full text search.
    pub fn eval_full_text_search_score(&self, selector_name: Option<&str>) -> String {
        format!("SCORE({})", selector_name.unwrap_or_default())
    }
}

impl BaseSqlGenerator for Sql2Generator {
    fn value_converter(&self) -> &ValueConverter {
        &self.value_converter
    }

    fn as_sql2(&self) -> Option<&Sql2Generator> {
        Some(self)
    }

    fn eval_cast_literal(&self, literal: &str, r#type: &str) -> String {
        format!("CAST('{literal}' AS {type})")
    }

    fn eval_selector(&self, node_type_name: &str, selector_name: Option<&str>) -> String {
        let r#type = brackets(node_type_name);
        match selector_name {
            // A selector with the name of the type is implicit in SQL2.
            Some(name) if name != node_type_name => format!("{type} AS {name}"),
            _ => r#type.into_owned(),
        }
    }

    fn eval_path(&self, path: &str) -> String {
        // A path with brackets has the quotes that the user wants.
        if matches!(path, "" | "0") || path.starts_with('[') || path.ends_with(']') {
            path.to_owned()
        } else if path.contains([' ', '.']) {
            format!("[\"{path}\"]")
        } else {
            format!("[{path}]")
        }
    }

    fn eval_columns(&self, columns: &[String]) -> String {
        if columns.is_empty() {
            "*".to_owned()
        } else {
            columns.join(", ")
        }
    }

    fn eval_column(
        &self,
        selector_name: &str,
        property_name: Option<&str>,
        column_name: Option<&str>,
    ) -> Result<String, Thrown> {
        let Some(property_name) = property_name else {
            if column_name.is_none() {
                return Ok(format!("{}.*", brackets(selector_name)));
            }
            return Err(Thrown::new(
                "TypeError",
                "PHPCR\\Util\\QOM\\Sql2Generator::evalPropertyValue(): Argument #1 \
                 ($propertyName) must be of type string, null given",
                0,
            ));
        };
        let property = self.eval_property_value(property_name, Some(selector_name));
        Ok(match column_name {
            // A column with the name of the property is implicit in SQL2.
            Some(name) if name != property_name => format!("{property} AS {name}"),
            _ => property,
        })
    }

    fn eval_property_existence(&self, selector_name: Option<&str>, property_name: &str) -> String {
        format!(
            "{} IS NOT NULL",
            self.eval_property_value(property_name, selector_name)
        )
    }

    fn eval_property_value(&self, property_name: &str, selector_name: Option<&str>) -> String {
        let property = if property_name == "*" || property_name.starts_with('[') {
            Cow::Borrowed(property_name)
        } else {
            Cow::Owned(format!("[{property_name}]"))
        };
        match selector_name {
            Some(name) => format!("{}.{property}", brackets(name)),
            None => property.into_owned(),
        }
    }

    fn eval_child_node(&self, path: &str, selector_name: Option<&str>) -> String {
        path_function("ISCHILDNODE", path, selector_name)
    }

    fn eval_descendant_node(&self, path: &str, selector_name: Option<&str>) -> String {
        path_function("ISDESCENDANTNODE", path, selector_name)
    }

    fn eval_full_text_search(
        &self,
        selector_name: &str,
        search_expression: &str,
        property_name: Option<&str>,
    ) -> String {
        let property_name = property_name
            .filter(|name| !matches!(*name, "" | "0"))
            .unwrap_or("*");
        format!(
            "CONTAINS({}, {search_expression})",
            self.eval_property_value(property_name, Some(selector_name))
        )
    }
}

fn path_function(function: &str, path: &str, selector_name: Option<&str>) -> String {
    selector_name.map_or_else(
        || format!("{function}({path})"),
        |name| format!("{function}({}, {path})", brackets(name)),
    )
}

/// The name in brackets when it has a `:` and no brackets.
fn brackets(name: &str) -> Cow<'_, str> {
    if !name.starts_with('[') && !name.ends_with(']') && name.contains(':') {
        Cow::Owned(format!("[{name}]"))
    } else {
        Cow::Borrowed(name)
    }
}
