//! The templates that a node type manager gives the CND parser: this package
//! has only their interfaces, as upstream. The start values are the ones of
//! jackalope/jackalope, which `oracle/recorders/phpcr_utils.php` uses.
//!
//! Upstream: none

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::PropertyType;
use php2rs_phpcr_phpcr::mocks::MockNodeTypeManager;
use php2rs_phpcr_phpcr::node_type::{
    ItemDefinitionInterface, NodeDefinitionInterface, NodeDefinitionTemplateInterface,
    NodeTypeDefinitionInterface, NodeTypeInterface, NodeTypeTemplateInterface,
    PropertyDefinitionInterface, PropertyDefinitionTemplateInterface, Templates,
};
use php2rs_phpcr_phpcr::version::OnParentVersionAction;

/// What the templates of properties and child nodes have in common.
#[expect(clippy::struct_excessive_bools, reason = "the attributes of an item")]
#[derive(Debug, Clone)]
struct Item {
    name: Option<String>,
    auto_created: bool,
    mandatory: bool,
    on_parent_version: i64,
    protected: bool,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            name: None,
            auto_created: false,
            mandatory: false,
            on_parent_version: OnParentVersionAction::COPY,
            protected: false,
        }
    }
}

macro_rules! item_getters {
    ($template:ident) => {
        impl ItemDefinitionInterface for $template {
            fn get_declaring_node_type(
                &self,
            ) -> Result<Option<Arc<dyn NodeTypeInterface>>, Thrown> {
                Ok(None)
            }

            fn get_name(&self) -> Option<String> {
                self.item.lock().unwrap().name.clone()
            }

            fn is_auto_created(&self) -> bool {
                self.item.lock().unwrap().auto_created
            }

            fn is_mandatory(&self) -> bool {
                self.item.lock().unwrap().mandatory
            }

            fn get_on_parent_version(&self) -> i64 {
                self.item.lock().unwrap().on_parent_version
            }

            fn is_protected(&self) -> bool {
                self.item.lock().unwrap().protected
            }
        }
    };
}

macro_rules! item_setters {
    () => {
        fn set_name(&self, name: &str) {
            self.item.lock().unwrap().name = Some(name.to_owned());
        }

        fn set_auto_created(&self, auto_created: bool) {
            self.item.lock().unwrap().auto_created = auto_created;
        }

        fn set_mandatory(&self, mandatory: bool) {
            self.item.lock().unwrap().mandatory = mandatory;
        }

        fn set_on_parent_version(&self, opv: i64) {
            self.item.lock().unwrap().on_parent_version = opv;
        }

        fn set_protected(&self, protected_status: bool) {
            self.item.lock().unwrap().protected = protected_status;
        }
    };
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "the attributes of a property"
)]
#[derive(Debug, Default)]
struct PropertyFields {
    required_type: Option<i64>,
    constraints: Vec<String>,
    defaults: Vec<Value>,
    multiple: bool,
    operators: Vec<String>,
    full_text_searchable: bool,
    query_orderable: bool,
}

#[derive(Debug, Default)]
struct PropertyTemplate {
    item: Mutex<Item>,
    fields: Mutex<PropertyFields>,
}

item_getters!(PropertyTemplate);

impl PropertyDefinitionInterface for PropertyTemplate {
    fn get_required_type(&self) -> i64 {
        let required = self.fields.lock().unwrap().required_type;
        required.unwrap_or(PropertyType::STRING)
    }

    fn get_value_constraints(&self) -> Option<Vec<String>> {
        Some(self.fields.lock().unwrap().constraints.clone())
    }

    fn get_default_values(&self) -> Option<Vec<Value>> {
        Some(self.fields.lock().unwrap().defaults.clone())
    }

    fn is_multiple(&self) -> bool {
        self.fields.lock().unwrap().multiple
    }

    fn get_available_query_operators(&self) -> Vec<String> {
        self.fields.lock().unwrap().operators.clone()
    }

    fn is_full_text_searchable(&self) -> bool {
        self.fields.lock().unwrap().full_text_searchable
    }

    fn is_query_orderable(&self) -> bool {
        self.fields.lock().unwrap().query_orderable
    }
}

impl PropertyDefinitionTemplateInterface for PropertyTemplate {
    item_setters!();

    fn set_required_type(&self, r#type: i64) {
        self.fields.lock().unwrap().required_type = Some(r#type);
    }

    fn set_value_constraints(&self, constraints: &[String]) {
        self.fields.lock().unwrap().constraints = constraints.to_vec();
    }

    fn set_default_values(&self, default_values: &[Value]) {
        self.fields.lock().unwrap().defaults = default_values.to_vec();
    }

    fn set_multiple(&self, multiple: bool) {
        self.fields.lock().unwrap().multiple = multiple;
    }

    fn set_available_query_operators(&self, operators: &[String]) {
        self.fields.lock().unwrap().operators = operators.to_vec();
    }

    fn set_full_text_searchable(&self, full_text_searchable: bool) {
        self.fields.lock().unwrap().full_text_searchable = full_text_searchable;
    }

    fn set_query_orderable(&self, query_orderable: bool) {
        self.fields.lock().unwrap().query_orderable = query_orderable;
    }
}

#[derive(Debug, Default)]
struct ChildFields {
    required_types: Option<Vec<String>>,
    default_type: Option<String>,
    same_name_siblings: bool,
}

#[derive(Debug, Default)]
struct ChildTemplate {
    item: Mutex<Item>,
    fields: Mutex<ChildFields>,
}

item_getters!(ChildTemplate);

impl NodeDefinitionInterface for ChildTemplate {
    fn get_required_primary_types(
        &self,
    ) -> Result<Option<Vec<Arc<dyn NodeTypeInterface>>>, Thrown> {
        Ok(None)
    }

    fn get_required_primary_type_names(&self) -> Option<Vec<String>> {
        self.fields.lock().unwrap().required_types.clone()
    }

    fn get_default_primary_type(&self) -> Result<Option<Arc<dyn NodeTypeInterface>>, Thrown> {
        Ok(None)
    }

    fn get_default_primary_type_name(&self) -> Option<String> {
        self.fields.lock().unwrap().default_type.clone()
    }

    fn allows_same_name_siblings(&self) -> bool {
        self.fields.lock().unwrap().same_name_siblings
    }
}

impl NodeDefinitionTemplateInterface for ChildTemplate {
    item_setters!();

    fn set_required_primary_type_names(&self, required_primary_type_names: &[String]) {
        self.fields.lock().unwrap().required_types = Some(required_primary_type_names.to_vec());
    }

    fn set_default_primary_type_name(&self, default_primary_type_name: Option<&str>) {
        self.fields.lock().unwrap().default_type = default_primary_type_name.map(str::to_owned);
    }

    fn set_same_name_siblings(&self, allow_same_name_siblings: bool) {
        self.fields.lock().unwrap().same_name_siblings = allow_same_name_siblings;
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "the attributes of a node type"
)]
#[derive(Debug, Default)]
struct TypeFields {
    name: Option<String>,
    super_types: Option<Vec<String>>,
    is_abstract: bool,
    mixin: bool,
    not_queryable: bool,
    orderable: bool,
    primary_item: Option<String>,
}

#[derive(Debug, Default)]
struct TypeTemplate {
    fields: Mutex<TypeFields>,
    properties: Templates<dyn PropertyDefinitionInterface>,
    children: Templates<dyn NodeDefinitionInterface>,
}

impl NodeTypeDefinitionInterface for TypeTemplate {
    fn get_name(&self) -> Option<String> {
        self.fields.lock().unwrap().name.clone()
    }

    fn get_declared_supertype_names(&self) -> Vec<String> {
        let names = self.fields.lock().unwrap().super_types.clone();
        names.unwrap_or_else(|| vec!["nt:base".to_owned()])
    }

    fn is_abstract(&self) -> bool {
        self.fields.lock().unwrap().is_abstract
    }

    fn is_mixin(&self) -> bool {
        self.fields.lock().unwrap().mixin
    }

    fn has_orderable_child_nodes(&self) -> bool {
        self.fields.lock().unwrap().orderable
    }

    fn is_queryable(&self) -> bool {
        !self.fields.lock().unwrap().not_queryable
    }

    fn get_primary_item_name(&self) -> Option<String> {
        self.fields.lock().unwrap().primary_item.clone()
    }

    fn get_declared_property_definitions(
        &self,
    ) -> Option<Vec<Arc<dyn PropertyDefinitionInterface>>> {
        Some(self.properties.to_vec())
    }

    fn get_declared_child_node_definitions(&self) -> Option<Vec<Arc<dyn NodeDefinitionInterface>>> {
        Some(self.children.to_vec())
    }
}

impl NodeTypeTemplateInterface for TypeTemplate {
    fn set_name(&self, name: &str) {
        self.fields.lock().unwrap().name = Some(name.to_owned());
    }

    fn set_declared_super_type_names(&self, names: &[String]) {
        self.fields.lock().unwrap().super_types = Some(names.to_vec());
    }

    fn set_abstract(&self, abstract_status: bool) {
        self.fields.lock().unwrap().is_abstract = abstract_status;
    }

    fn set_mixin(&self, mixin: bool) {
        self.fields.lock().unwrap().mixin = mixin;
    }

    fn set_orderable_child_nodes(&self, orderable: bool) {
        self.fields.lock().unwrap().orderable = orderable;
    }

    fn set_primary_item_name(&self, name: &str) {
        self.fields.lock().unwrap().primary_item = Some(name.to_owned());
    }

    fn set_queryable(&self, queryable: bool) {
        self.fields.lock().unwrap().not_queryable = !queryable;
    }

    fn get_property_definition_templates(&self) -> Templates<dyn PropertyDefinitionInterface> {
        self.properties.clone()
    }

    fn get_node_definition_templates(&self) -> Templates<dyn NodeDefinitionInterface> {
        self.children.clone()
    }
}

/// A node type manager that makes empty templates.
pub fn template_manager() -> MockNodeTypeManager {
    let mut manager = MockNodeTypeManager::new();
    manager
        .expect_create_node_type_template()
        .returning(|_| Ok(Arc::new(TypeTemplate::default())));
    manager
        .expect_create_node_definition_template()
        .returning(|| Ok(Arc::new(ChildTemplate::default())));
    manager
        .expect_create_property_definition_template()
        .returning(|| Ok(Arc::new(PropertyTemplate::default())));
    manager
}
