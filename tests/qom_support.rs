//! A small query object model for the tests: this package has only the
//! interfaces of one, as upstream.
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_ORDER_ASCENDING, JCR_ORDER_DESCENDING,
};
use php2rs_phpcr_phpcr::query::qom::{
    AndInterface, BindVariableValueInterface, ChildNodeInterface, ChildNodeJoinConditionInterface,
    ColumnInterface, ComparisonInterface, ConstraintInterface, ConstraintKind,
    DescendantNodeInterface, DescendantNodeJoinConditionInterface, DynamicOperandInterface,
    EquiJoinConditionInterface, FullTextSearchInterface, FullTextSearchScoreInterface,
    JoinConditionInterface, JoinConditionKind, JoinInterface, LengthInterface, LiteralInterface,
    LowerCaseInterface, NodeLocalNameInterface, NodeNameInterface, NotInterface, OperandInterface,
    OperandKind, OrInterface, OrderingInterface, PropertyExistenceInterface,
    PropertyValueInterface, QueryObjectModelFactoryInterface, QueryObjectModelInterface,
    SameNodeInterface, SameNodeJoinConditionInterface, SelectorInterface, SourceInterface,
    SourceKind, StaticOperandInterface, UpperCaseInterface,
};
use php2rs_phpcr_phpcr::query::{QueryInterface, QueryResultInterface};
use php2rs_phpcr_phpcr::{ExceptionClass, NodeInterface, UnsupportedRepositoryOperationException};

/// Which interface a [`Part`] stands for. `Other` is an object of the common
/// interface alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Is {
    #[default]
    Other,
    And,
    BindVariable,
    ChildNode,
    ChildNodeJoinCondition,
    Column,
    Comparison,
    DescendantNode,
    DescendantNodeJoinCondition,
    EquiJoinCondition,
    FullTextSearch,
    FullTextSearchScore,
    Join,
    Length,
    Literal,
    LowerCase,
    Not,
    NodeLocalName,
    NodeName,
    Or,
    Ordering,
    PropertyExistence,
    PropertyValue,
    SameNode,
    SameNodeJoinCondition,
    Selector,
    UpperCase,
}

/// A part of a query: one type for all the interfaces.
#[derive(Debug, Default)]
pub struct Part {
    is: Is,
    /// The strings, in the order of the arguments of the factory.
    texts: Vec<Option<String>>,
    constraints: Vec<Arc<dyn ConstraintInterface>>,
    sources: Vec<Arc<dyn SourceInterface>>,
    condition: Option<Arc<dyn JoinConditionInterface>>,
    operand: Option<Arc<dyn DynamicOperandInterface>>,
    static_operand: Option<Arc<dyn StaticOperandInterface>>,
    property_value: Option<Arc<dyn PropertyValueInterface>>,
    literal: Value,
}

impl Part {
    fn new<const N: usize>(is: Is, texts: [Option<&str>; N]) -> Self {
        Self {
            is,
            texts: texts.map(|text| text.map(str::to_owned)).into(),
            ..Self::default()
        }
    }

    fn text(&self, index: usize) -> &str {
        self.optional(index).unwrap()
    }

    fn optional(&self, index: usize) -> Option<&str> {
        self.texts[index].as_deref()
    }
}

/// `impl Interface for Part`, with each method as the text of an index.
macro_rules! texts {
    ($($interface:ident { $($method:ident: $index:literal),* })*) => {
        $(impl $interface for Part {
            $(fn $method(&self) -> &str {
                self.text($index)
            })*
        })*
    };
}

texts! {
    BindVariableValueInterface { get_bind_variable_name: 0 }
    ChildNodeInterface { get_selector_name: 0, get_parent_path: 1 }
    ChildNodeJoinConditionInterface { get_child_selector_name: 0, get_parent_selector_name: 1 }
    DescendantNodeInterface { get_selector_name: 0, get_ancestor_path: 1 }
    DescendantNodeJoinConditionInterface {
        get_descendant_selector_name: 0, get_ancestor_selector_name: 1
    }
    EquiJoinConditionInterface {
        get_selector1_name: 0, get_property1_name: 1, get_selector2_name: 2, get_property2_name: 3
    }
    FullTextSearchScoreInterface { get_selector_name: 0 }
    NodeLocalNameInterface { get_selector_name: 0 }
    NodeNameInterface { get_selector_name: 0 }
    PropertyExistenceInterface { get_selector_name: 0, get_property_name: 1 }
    PropertyValueInterface { get_selector_name: 0, get_property_name: 1 }
    SameNodeInterface { get_selector_name: 0, get_path: 1 }
    SelectorInterface { get_selector_name: 0, get_node_type_name: 1 }
}

impl SameNodeJoinConditionInterface for Part {
    fn get_selector1_name(&self) -> &str {
        self.text(0)
    }

    fn get_selector2_name(&self) -> &str {
        self.text(1)
    }

    fn get_selector2_path(&self) -> Option<&str> {
        self.optional(2)
    }
}

impl ColumnInterface for Part {
    fn get_selector_name(&self) -> &str {
        self.text(0)
    }

    fn get_property_name(&self) -> Option<&str> {
        self.optional(1)
    }

    fn get_column_name(&self) -> Option<&str> {
        self.optional(2)
    }
}

impl AndInterface for Part {
    fn get_constraint1(&self) -> &Arc<dyn ConstraintInterface> {
        &self.constraints[0]
    }

    fn get_constraint2(&self) -> &Arc<dyn ConstraintInterface> {
        &self.constraints[1]
    }
}

impl OrInterface for Part {
    fn get_constraint1(&self) -> &Arc<dyn ConstraintInterface> {
        &self.constraints[0]
    }

    fn get_constraint2(&self) -> &Arc<dyn ConstraintInterface> {
        &self.constraints[1]
    }
}

impl NotInterface for Part {
    fn get_constraint(&self) -> &Arc<dyn ConstraintInterface> {
        &self.constraints[0]
    }
}

impl ComparisonInterface for Part {
    fn get_operand1(&self) -> &Arc<dyn DynamicOperandInterface> {
        self.operand.as_ref().unwrap()
    }

    fn get_operator(&self) -> &str {
        self.text(0)
    }

    fn get_operand2(&self) -> &Arc<dyn StaticOperandInterface> {
        self.static_operand.as_ref().unwrap()
    }
}

impl FullTextSearchInterface for Part {
    fn get_selector_name(&self) -> &str {
        self.text(0)
    }

    fn get_property_name(&self) -> Option<&str> {
        self.optional(1)
    }

    fn get_full_text_search_expression(&self) -> &Arc<dyn StaticOperandInterface> {
        self.static_operand.as_ref().unwrap()
    }
}

impl JoinInterface for Part {
    fn get_left(&self) -> &Arc<dyn SourceInterface> {
        &self.sources[0]
    }

    fn get_right(&self) -> &Arc<dyn SourceInterface> {
        &self.sources[1]
    }

    fn get_join_type(&self) -> &str {
        self.text(0)
    }

    fn get_join_condition(&self) -> &Arc<dyn JoinConditionInterface> {
        self.condition.as_ref().unwrap()
    }
}

impl LengthInterface for Part {
    fn get_property_value(&self) -> &Arc<dyn PropertyValueInterface> {
        self.property_value.as_ref().unwrap()
    }
}

impl LiteralInterface for Part {
    fn get_literal_value(&self) -> &Value {
        &self.literal
    }
}

impl LowerCaseInterface for Part {
    fn get_operand(&self) -> &Arc<dyn DynamicOperandInterface> {
        self.operand.as_ref().unwrap()
    }
}

impl UpperCaseInterface for Part {
    fn get_operand(&self) -> &Arc<dyn DynamicOperandInterface> {
        self.operand.as_ref().unwrap()
    }
}

impl OrderingInterface for Part {
    fn get_operand(&self) -> &Arc<dyn DynamicOperandInterface> {
        self.operand.as_ref().unwrap()
    }

    fn get_order(&self) -> &str {
        self.text(0)
    }
}

impl DynamicOperandInterface for Part {}

impl StaticOperandInterface for Part {}

impl OperandInterface for Part {
    fn kind(&self) -> OperandKind<'_> {
        match self.is {
            Is::FullTextSearchScore => OperandKind::FullTextSearchScore(self),
            Is::Length => OperandKind::Length(self),
            Is::LowerCase => OperandKind::LowerCase(self),
            Is::NodeLocalName => OperandKind::NodeLocalName(self),
            Is::NodeName => OperandKind::NodeName(self),
            Is::PropertyValue => OperandKind::PropertyValue(self),
            Is::UpperCase => OperandKind::UpperCase(self),
            Is::BindVariable => OperandKind::BindVariableValue(self),
            Is::Literal => OperandKind::Literal(self),
            _ => OperandKind::Other,
        }
    }
}

impl ConstraintInterface for Part {
    fn kind(&self) -> ConstraintKind<'_> {
        match self.is {
            Is::And => ConstraintKind::And(self),
            Is::ChildNode => ConstraintKind::ChildNode(self),
            Is::Comparison => ConstraintKind::Comparison(self),
            Is::DescendantNode => ConstraintKind::DescendantNode(self),
            Is::FullTextSearch => ConstraintKind::FullTextSearch(self),
            Is::Not => ConstraintKind::Not(self),
            Is::Or => ConstraintKind::Or(self),
            Is::PropertyExistence => ConstraintKind::PropertyExistence(self),
            Is::SameNode => ConstraintKind::SameNode(self),
            _ => ConstraintKind::Other,
        }
    }
}

impl SourceInterface for Part {
    fn kind(&self) -> SourceKind<'_> {
        match self.is {
            Is::Join => SourceKind::Join(self),
            Is::Selector => SourceKind::Selector(self),
            _ => SourceKind::Other,
        }
    }
}

impl JoinConditionInterface for Part {
    fn kind(&self) -> JoinConditionKind<'_> {
        match self.is {
            Is::ChildNodeJoinCondition => JoinConditionKind::ChildNodeJoinCondition(self),
            Is::DescendantNodeJoinCondition => JoinConditionKind::DescendantNodeJoinCondition(self),
            Is::EquiJoinCondition => JoinConditionKind::EquiJoinCondition(self),
            Is::SameNodeJoinCondition => JoinConditionKind::SameNodeJoinCondition(self),
            _ => JoinConditionKind::Other,
        }
    }
}

/// The query of a [`Factory`]. It cannot run.
#[derive(Debug)]
struct Model {
    source: Arc<dyn SourceInterface>,
    constraint: Option<Arc<dyn ConstraintInterface>>,
    orderings: Vec<Arc<dyn OrderingInterface>>,
    columns: Vec<Arc<dyn ColumnInterface>>,
}

fn unsupported<T>() -> Result<T, Thrown> {
    Err(UnsupportedRepositoryOperationException::thrown(
        "This query cannot run.",
    ))
}

impl QueryInterface for Model {
    fn bind_value(&self, _var_name: &str, _value: &Value) -> Result<(), Thrown> {
        unsupported()
    }

    fn execute(&self) -> Result<Arc<dyn QueryResultInterface>, Thrown> {
        unsupported()
    }

    fn cancel(&self) -> Result<bool, Thrown> {
        unsupported()
    }

    fn get_bind_variable_names(&self) -> Result<Vec<String>, Thrown> {
        unsupported()
    }

    fn set_limit(&self, _limit: i64) -> Result<(), Thrown> {
        unsupported()
    }

    fn set_offset(&self, _offset: i64) -> Result<(), Thrown> {
        unsupported()
    }

    fn get_statement(&self) -> Result<String, Thrown> {
        unsupported()
    }

    fn get_language(&self) -> Result<String, Thrown> {
        unsupported()
    }

    fn get_stored_query_path(&self) -> Result<Option<String>, Thrown> {
        unsupported()
    }

    fn store_as_node(&self, _abs_path: &str) -> Result<Arc<dyn NodeInterface>, Thrown> {
        unsupported()
    }
}

impl QueryObjectModelInterface for Model {
    fn get_source(&self) -> Arc<dyn SourceInterface> {
        Arc::clone(&self.source)
    }

    fn get_constraint(&self) -> Option<Arc<dyn ConstraintInterface>> {
        self.constraint.clone()
    }

    fn get_orderings(&self) -> Vec<Arc<dyn OrderingInterface>> {
        self.orderings.clone()
    }

    fn get_columns(&self) -> Vec<Arc<dyn ColumnInterface>> {
        self.columns.clone()
    }
}

/// The factory of the parts.
#[derive(Debug)]
pub struct Factory;

/// The methods of the factory that keep their texts, and no more.
macro_rules! of_texts {
    ($($method:ident($($argument:ident),*) -> $interface:ident, $is:ident;)*) => {
        $(fn $method(&self, $($argument: &str),*) -> Result<Arc<dyn $interface>, Thrown> {
            Ok(Arc::new(Part::new(Is::$is, [$(Some($argument)),*])))
        })*
    };
}

impl QueryObjectModelFactoryInterface for Factory {
    of_texts! {
        selector(selector_name, node_type_name) -> SelectorInterface, Selector;
        equi_join_condition(s1, p1, s2, p2) -> EquiJoinConditionInterface, EquiJoinCondition;
        child_node_join_condition(child, parent)
            -> ChildNodeJoinConditionInterface, ChildNodeJoinCondition;
        descendant_node_join_condition(descendant, ancestor)
            -> DescendantNodeJoinConditionInterface, DescendantNodeJoinCondition;
        property_existence(selector_name, property_name)
            -> PropertyExistenceInterface, PropertyExistence;
        same_node(selector_name, path) -> SameNodeInterface, SameNode;
        child_node(selector_name, path) -> ChildNodeInterface, ChildNode;
        descendant_node(selector_name, path) -> DescendantNodeInterface, DescendantNode;
        property_value(selector_name, property_name) -> PropertyValueInterface, PropertyValue;
        node_name(selector_name) -> NodeNameInterface, NodeName;
        node_local_name(selector_name) -> NodeLocalNameInterface, NodeLocalName;
        full_text_search_score(selector_name)
            -> FullTextSearchScoreInterface, FullTextSearchScore;
        bind_variable(name) -> BindVariableValueInterface, BindVariable;
    }

    fn create_query(
        &self,
        source: &Arc<dyn SourceInterface>,
        constraint: Option<&Arc<dyn ConstraintInterface>>,
        orderings: &[Arc<dyn OrderingInterface>],
        columns: &[Arc<dyn ColumnInterface>],
    ) -> Result<Arc<dyn QueryObjectModelInterface>, Thrown> {
        Ok(Arc::new(Model {
            source: Arc::clone(source),
            constraint: constraint.cloned(),
            orderings: orderings.to_vec(),
            columns: columns.to_vec(),
        }))
    }

    fn join(
        &self,
        left: &Arc<dyn SourceInterface>,
        right: &Arc<dyn SourceInterface>,
        join_type: &str,
        join_condition: &Arc<dyn JoinConditionInterface>,
    ) -> Result<Arc<dyn JoinInterface>, Thrown> {
        Ok(Arc::new(Part {
            sources: vec![Arc::clone(left), Arc::clone(right)],
            condition: Some(Arc::clone(join_condition)),
            ..Part::new(Is::Join, [Some(join_type)])
        }))
    }

    fn same_node_join_condition(
        &self,
        selector1_name: &str,
        selector2_name: &str,
        selector2_path: Option<&str>,
    ) -> Result<Arc<dyn SameNodeJoinConditionInterface>, Thrown> {
        Ok(Arc::new(Part::new(
            Is::SameNodeJoinCondition,
            [Some(selector1_name), Some(selector2_name), selector2_path],
        )))
    }

    fn and_constraint(
        &self,
        constraint1: &Arc<dyn ConstraintInterface>,
        constraint2: &Arc<dyn ConstraintInterface>,
    ) -> Result<Arc<dyn AndInterface>, Thrown> {
        Ok(Arc::new(Part {
            constraints: vec![Arc::clone(constraint1), Arc::clone(constraint2)],
            ..Part::new(Is::And, [])
        }))
    }

    fn or_constraint(
        &self,
        constraint1: &Arc<dyn ConstraintInterface>,
        constraint2: &Arc<dyn ConstraintInterface>,
    ) -> Result<Arc<dyn OrInterface>, Thrown> {
        Ok(Arc::new(Part {
            constraints: vec![Arc::clone(constraint1), Arc::clone(constraint2)],
            ..Part::new(Is::Or, [])
        }))
    }

    fn not_constraint(
        &self,
        constraint: &Arc<dyn ConstraintInterface>,
    ) -> Result<Arc<dyn NotInterface>, Thrown> {
        Ok(Arc::new(Part {
            constraints: vec![Arc::clone(constraint)],
            ..Part::new(Is::Not, [])
        }))
    }

    fn comparison(
        &self,
        operand1: &Arc<dyn DynamicOperandInterface>,
        operator: &str,
        operand2: &Arc<dyn StaticOperandInterface>,
    ) -> Result<Arc<dyn ComparisonInterface>, Thrown> {
        Ok(Arc::new(Part {
            operand: Some(Arc::clone(operand1)),
            static_operand: Some(Arc::clone(operand2)),
            ..Part::new(Is::Comparison, [Some(operator)])
        }))
    }

    fn full_text_search(
        &self,
        selector_name: &str,
        property_name: Option<&str>,
        full_text_search_expression: &str,
    ) -> Result<Arc<dyn FullTextSearchInterface>, Thrown> {
        Ok(Arc::new(Part {
            static_operand: Some(self.literal(&Value::from(full_text_search_expression))?),
            ..Part::new(Is::FullTextSearch, [Some(selector_name), property_name])
        }))
    }

    fn length(
        &self,
        property_value: &Arc<dyn PropertyValueInterface>,
    ) -> Result<Arc<dyn LengthInterface>, Thrown> {
        Ok(Arc::new(Part {
            property_value: Some(Arc::clone(property_value)),
            ..Part::new(Is::Length, [])
        }))
    }

    fn lower_case(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn LowerCaseInterface>, Thrown> {
        Ok(Arc::new(Part {
            operand: Some(Arc::clone(operand)),
            ..Part::new(Is::LowerCase, [])
        }))
    }

    fn upper_case(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn UpperCaseInterface>, Thrown> {
        Ok(Arc::new(Part {
            operand: Some(Arc::clone(operand)),
            ..Part::new(Is::UpperCase, [])
        }))
    }

    fn literal(&self, literal_value: &Value) -> Result<Arc<dyn LiteralInterface>, Thrown> {
        Ok(Arc::new(Part {
            literal: literal_value.clone(),
            ..Part::new(Is::Literal, [])
        }))
    }

    fn ascending(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn OrderingInterface>, Thrown> {
        Ok(Arc::new(Part {
            operand: Some(Arc::clone(operand)),
            ..Part::new(Is::Ordering, [Some(JCR_ORDER_ASCENDING)])
        }))
    }

    fn descending(
        &self,
        operand: &Arc<dyn DynamicOperandInterface>,
    ) -> Result<Arc<dyn OrderingInterface>, Thrown> {
        Ok(Arc::new(Part {
            operand: Some(Arc::clone(operand)),
            ..Part::new(Is::Ordering, [Some(JCR_ORDER_DESCENDING)])
        }))
    }

    fn column(
        &self,
        selector_name: &str,
        property_name: Option<&str>,
        column_name: Option<&str>,
    ) -> Result<Arc<dyn ColumnInterface>, Thrown> {
        Ok(Arc::new(Part::new(
            Is::Column,
            [Some(selector_name), property_name, column_name],
        )))
    }
}
