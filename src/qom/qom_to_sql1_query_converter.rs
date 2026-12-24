//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/QomToSql1QueryConverter.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, ConstraintKind, DynamicOperandInterface, OperandKind, SourceInterface,
    SourceKind,
};

use super::base_qom_to_sql_query_converter::invalid_argument;
use super::{
    BaseQomToSqlQueryConverter, BaseSqlGenerator, NotSupportedConstraintException,
    NotSupportedOperandException,
};

/// Converts the query object model to SQL, the query language of JCR 1.0.
#[derive(Debug)]
pub struct QomToSql1QueryConverter {
    generator: Box<dyn BaseSqlGenerator>,
}

impl QomToSql1QueryConverter {
    /// A converter that writes the query with `generator`.
    pub fn new(generator: impl BaseSqlGenerator + 'static) -> Self {
        Self {
            generator: Box::new(generator),
        }
    }
}

impl BaseQomToSqlQueryConverter for QomToSql1QueryConverter {
    fn generator(&self) -> &dyn BaseSqlGenerator {
        &*self.generator
    }

    fn convert_source(&self, source: &dyn SourceInterface) -> Result<String, Thrown> {
        match source.kind() {
            SourceKind::Selector(selector) => Ok(self.convert_selector(selector)),
            _ => Err(invalid_argument("Invalid Source")),
        }
    }

    fn convert_constraint(&self, constraint: &dyn ConstraintInterface) -> Result<String, Thrown> {
        Ok(match constraint.kind() {
            ConstraintKind::And(and) => self.generator.eval_and(
                &self.convert_constraint(&**and.get_constraint1())?,
                &self.convert_constraint(&**and.get_constraint2())?,
            ),
            ConstraintKind::Or(or) => self.generator.eval_or(
                &self.convert_constraint(&**or.get_constraint1())?,
                &self.convert_constraint(&**or.get_constraint2())?,
            ),
            ConstraintKind::Not(not) => self
                .generator
                .eval_not(&self.convert_constraint(&**not.get_constraint())?),
            ConstraintKind::Comparison(comparison) => self.convert_comparison(comparison)?,
            ConstraintKind::PropertyExistence(existence) => {
                self.convert_property_existence(existence)
            }
            ConstraintKind::FullTextSearch(search) => self.convert_full_text_search(search)?,
            ConstraintKind::SameNode(_) => {
                return Err(NotSupportedConstraintException::from_constraint(
                    "PHPCR\\Query\\QOM\\SameNodeInterface",
                ));
            }
            ConstraintKind::ChildNode(child) => self
                .generator
                .eval_child_node(&self.convert_path(child.get_parent_path()), None),
            ConstraintKind::DescendantNode(descendant) => self
                .generator
                .eval_descendant_node(&self.convert_path(descendant.get_ancestor_path()), None),
            ConstraintKind::Other => return Err(invalid_argument("Invalid operand")),
        })
    }

    fn convert_dynamic_operand(
        &self,
        operand: &dyn DynamicOperandInterface,
    ) -> Result<String, Thrown> {
        let not_supported = |interface| {
            Err(NotSupportedOperandException::from_operand(&format!(
                "PHPCR\\Query\\QOM\\{interface}"
            )))
        };
        match operand.kind() {
            OperandKind::PropertyValue(value) => Ok(self.convert_property_value(value)),
            OperandKind::Length(_) => not_supported("LengthInterface"),
            OperandKind::NodeName(_) => not_supported("NodeNameInterface"),
            OperandKind::NodeLocalName(_) => not_supported("NodeLocalNameInterface"),
            OperandKind::FullTextSearchScore(_) => not_supported("FullTextSearchScoreInterface"),
            OperandKind::LowerCase(lower) => {
                let operand = self.convert_dynamic_operand(&**lower.get_operand())?;
                Ok(self.generator.eval_lower(&operand))
            }
            OperandKind::UpperCase(upper) => {
                let operand = self.convert_dynamic_operand(&**upper.get_operand())?;
                Ok(self.generator.eval_upper(&operand))
            }
            _ => Err(invalid_argument("Invalid operand")),
        }
    }
}
