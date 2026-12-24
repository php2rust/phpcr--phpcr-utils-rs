//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/QomToSql2QueryConverter.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, ConstraintKind, DynamicOperandInterface, JoinConditionInterface,
    JoinConditionKind, JoinInterface, OperandKind, SourceInterface, SourceKind,
};

use super::base_qom_to_sql_query_converter::invalid_argument;
use super::{
    BaseQomToSqlQueryConverter, BaseSqlGenerator, NotSupportedConstraintException,
    NotSupportedOperandException, Sql2Generator,
};

/// Converts the query object model to SQL2, the query language of JCR 2.0.
///
/// With a generator that is not a [`Sql2Generator`], the parts that only SQL2
/// has are errors.
#[derive(Debug)]
pub struct QomToSql2QueryConverter {
    generator: Box<dyn BaseSqlGenerator>,
}

impl QomToSql2QueryConverter {
    /// A converter that writes the query with `generator`.
    pub fn new(generator: impl BaseSqlGenerator + 'static) -> Self {
        Self {
            generator: Box::new(generator),
        }
    }

    fn sql2(&self, part: &str) -> Result<&Sql2Generator, Thrown> {
        self.generator.as_sql2().ok_or_else(|| {
            NotSupportedOperandException::with_message(&format!("Only SQL2 supports {part}"))
        })
    }

    fn convert_join(&self, join: &dyn JoinInterface) -> Result<String, Thrown> {
        let generator = self.sql2("join")?;
        let left = self.convert_source(&**join.get_left())?;
        let right = self.convert_source(&**join.get_right())?;
        let condition = self.convert_join_condition(&**join.get_join_condition())?;
        let join_type = generator.eval_join_type(join.get_join_type());
        Ok(generator.eval_join(&left, &right, &condition, &join_type))
    }

    fn convert_join_condition(
        &self,
        condition: &dyn JoinConditionInterface,
    ) -> Result<String, Thrown> {
        Ok(match condition.kind() {
            JoinConditionKind::EquiJoinCondition(condition) => {
                self.sql2("equi join condition")?.eval_equi_join_condition(
                    condition.get_selector1_name(),
                    condition.get_property1_name(),
                    condition.get_selector2_name(),
                    condition.get_property2_name(),
                )
            }
            JoinConditionKind::SameNodeJoinCondition(condition) => {
                let path = condition
                    .get_selector2_path()
                    .map(|path| self.convert_path(path));
                self.sql2("same node join condition")?
                    .eval_same_node_join_condition(
                        condition.get_selector1_name(),
                        condition.get_selector2_name(),
                        path.as_deref(),
                    )
            }
            JoinConditionKind::ChildNodeJoinCondition(condition) => self
                .sql2("child node join condition")?
                .eval_child_node_join_condition(
                    condition.get_child_selector_name(),
                    condition.get_parent_selector_name(),
                ),
            JoinConditionKind::DescendantNodeJoinCondition(condition) => self
                .sql2("descendant node join condition")?
                .eval_descendant_node_join_condition(
                    condition.get_descendant_selector_name(),
                    condition.get_ancestor_selector_name(),
                ),
            JoinConditionKind::Other => return Err(invalid_argument("Invalid operand")),
        })
    }
}

impl BaseQomToSqlQueryConverter for QomToSql2QueryConverter {
    fn generator(&self) -> &dyn BaseSqlGenerator {
        &*self.generator
    }

    fn convert_source(&self, source: &dyn SourceInterface) -> Result<String, Thrown> {
        match source.kind() {
            SourceKind::Selector(selector) => Ok(self.convert_selector(selector)),
            SourceKind::Join(join) => self.convert_join(join),
            SourceKind::Other => Err(invalid_argument("Invalid Source")),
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
            ConstraintKind::SameNode(same) => self
                .generator
                .as_sql2()
                .ok_or_else(|| {
                    NotSupportedConstraintException::with_message(
                        "Only SQL2 supports same node constraint",
                    )
                })?
                .eval_same_node(
                    &self.convert_path(same.get_path()),
                    Some(same.get_selector_name()),
                ),
            ConstraintKind::ChildNode(child) => self.generator.eval_child_node(
                &self.convert_path(child.get_parent_path()),
                Some(child.get_selector_name()),
            ),
            ConstraintKind::DescendantNode(descendant) => self.generator.eval_descendant_node(
                &self.convert_path(descendant.get_ancestor_path()),
                Some(descendant.get_selector_name()),
            ),
            ConstraintKind::Other => return Err(invalid_argument("Invalid operand")),
        })
    }

    fn convert_dynamic_operand(
        &self,
        operand: &dyn DynamicOperandInterface,
    ) -> Result<String, Thrown> {
        Ok(match operand.kind() {
            OperandKind::PropertyValue(value) => self.convert_property_value(value),
            OperandKind::Length(length) => self
                .sql2("length operand")?
                .eval_length(&self.convert_property_value(&**length.get_property_value())),
            OperandKind::NodeName(name) => self
                .sql2("node operand")?
                .eval_node_name(Some(name.get_selector_name())),
            OperandKind::NodeLocalName(name) => self
                .sql2("local node name operand")?
                .eval_node_local_name(Some(name.get_selector_name())),
            OperandKind::FullTextSearchScore(score) => self
                .sql2("fulltext search score operand")?
                .eval_full_text_search_score(Some(score.get_selector_name())),
            OperandKind::LowerCase(lower) => self
                .generator
                .eval_lower(&self.convert_dynamic_operand(&**lower.get_operand())?),
            OperandKind::UpperCase(upper) => self
                .generator
                .eval_upper(&self.convert_dynamic_operand(&**upper.get_operand())?),
            _ => return Err(invalid_argument("Invalid operand")),
        })
    }
}
