//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Writer/CndWriter.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::ops::to_string;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::node_type::{
    ItemDefinitionInterface, NodeDefinitionInterface, NodeTypeDefinitionInterface,
    PropertyDefinitionInterface,
};
use php2rs_phpcr_phpcr::version::OnParentVersionAction;
use php2rs_phpcr_phpcr::{NamespaceRegistryInterface, PropertyType};

/// Writes node types, and the namespaces that they use, as a CND text of
/// JCR 2.0.
#[derive(Debug)]
pub struct CndWriter {
    registry: Arc<dyn NamespaceRegistryInterface>,
    /// Prefix and URI of the namespaces of the node types.
    namespaces: Vec<(String, String)>,
}

impl CndWriter {
    /// A writer that gets the URIs of the namespaces from `registry`.
    pub const fn new(registry: Arc<dyn NamespaceRegistryInterface>) -> Self {
        Self {
            registry,
            namespaces: Vec::new(),
        }
    }

    /// The text for all node types, after the namespaces that they use. The
    /// namespaces of earlier calls are there too.
    ///
    /// # Errors
    ///
    /// `NamespaceException` when a prefix is not in the registry.
    pub fn write_string(
        &mut self,
        node_types: &[Arc<dyn NodeTypeDefinitionInterface>],
    ) -> Result<String, Thrown> {
        let mut types = String::new();
        for node_type in node_types {
            self.write_node_type(&mut types, &**node_type)?;
        }
        let mut cnd = String::new();
        for (prefix, uri) in &self.namespaces {
            line(&mut cnd, &format!("<{prefix}='{uri}'>"));
        }
        cnd.push_str(&types);
        Ok(cnd)
    }

    fn check_namespace(&mut self, name: &str) -> Result<(), Thrown> {
        if let Some((prefix, _)) = name.split_once(':') {
            let uri = self.registry.get_uri(prefix)?;
            match self
                .namespaces
                .iter_mut()
                .find(|(known, _)| known == prefix)
            {
                Some(entry) => entry.1 = uri,
                None => self.namespaces.push((prefix.to_owned(), uri)),
            }
        }
        Ok(())
    }

    fn write_node_type(
        &mut self,
        cnd: &mut String,
        node_type: &dyn NodeTypeDefinitionInterface,
    ) -> Result<(), Thrown> {
        let name = name_of(node_type.get_name())?;
        self.check_namespace(&name)?;
        cnd.extend(["[", &name, "]"]);
        let super_types = node_type.get_declared_supertype_names();
        for super_type in &super_types {
            self.check_namespace(super_type)?;
        }
        if !super_types.is_empty() {
            cnd.push_str(" > ");
            cnd.push_str(&super_types.join(", "));
        }
        cnd.push('\n');

        let mut attributes = Vec::new();
        if node_type.has_orderable_child_nodes() {
            attributes.push("orderable".to_owned());
        }
        if node_type.is_mixin() {
            attributes.push("mixin".to_owned());
        }
        if node_type.is_abstract() {
            attributes.push("abstract".to_owned());
        }
        attributes.push(
            if node_type.is_queryable() {
                "query"
            } else {
                "noquery"
            }
            .to_owned(),
        );
        if let Some(item) = truthy(node_type.get_primary_item_name()) {
            attributes.push(format!("primaryitem {item}"));
        }
        line(cnd, attributes.join(" ").trim());

        for property in node_type
            .get_declared_property_definitions()
            .unwrap_or_default()
        {
            self.write_property(cnd, &*property)?;
        }
        for child in node_type
            .get_declared_child_node_definitions()
            .unwrap_or_default()
        {
            self.write_child(cnd, &*child)?;
        }
        Ok(())
    }

    fn write_property(
        &mut self,
        cnd: &mut String,
        property: &dyn PropertyDefinitionInterface,
    ) -> Result<(), Thrown> {
        let name = name_of(property.get_name())?;
        self.check_namespace(&name)?;
        cnd.push_str("- ");
        cnd.push_str(&name);
        if property.get_required_type() != PropertyType::UNDEFINED {
            let r#type = PropertyType::name_from_value(property.get_required_type())?;
            cnd.extend([" (", r#type, ")"]);
        }
        cnd.push('\n');
        let defaults: Vec<String> = property
            .get_default_values()
            .unwrap_or_default()
            .iter()
            .map(text_of)
            .collect::<Result<_, _>>()?;
        if !defaults.is_empty() {
            line(cnd, &format!("= '{}'", defaults.join("', '")));
        }

        let mut attributes = String::new();
        add_common_attributes(&mut attributes, property);
        if property.is_multiple() {
            attributes.push_str("multiple ");
        }
        // Upstream has no "queryops" and no space here.
        attributes.push_str(&property.get_available_query_operators().join("', '"));
        if !property.is_full_text_searchable() {
            attributes.push_str("nofulltext ");
        }
        if !property.is_query_orderable() {
            attributes.push_str("noqueryorder ");
        }
        add_on_parent_version(&mut attributes, property)?;
        if !attributes.is_empty() {
            line(cnd, attributes.trim());
        }

        let constraints = property.get_value_constraints().unwrap_or_default();
        if !constraints.is_empty() {
            line(cnd, &format!("< '{}'", constraints.join("', '")));
        }
        Ok(())
    }

    fn write_child(
        &mut self,
        cnd: &mut String,
        child: &dyn NodeDefinitionInterface,
    ) -> Result<(), Thrown> {
        let name = name_of(child.get_name())?;
        self.check_namespace(&name)?;
        cnd.push_str("+ ");
        cnd.push_str(&name);
        let types = child.get_required_primary_type_names().unwrap_or_default();
        for name in &types {
            self.check_namespace(name)?;
        }
        if !types.is_empty() {
            cnd.extend([" (", &types.join(", "), ")"]);
        }
        if let Some(name) = truthy(child.get_default_primary_type_name()) {
            self.check_namespace(&name)?;
            cnd.push_str("\n= ");
            cnd.push_str(&name);
        }
        cnd.push('\n');

        let mut attributes = String::new();
        add_common_attributes(&mut attributes, child);
        add_on_parent_version(&mut attributes, child)?;
        if child.allows_same_name_siblings() {
            attributes.push_str("sns ");
        }
        if !attributes.is_empty() {
            line(cnd, attributes.trim());
        }
        Ok(())
    }
}

fn line(cnd: &mut String, text: &str) {
    cnd.push_str(text);
    cnd.push('\n');
}

fn add_common_attributes<T: ItemDefinitionInterface + ?Sized>(attributes: &mut String, item: &T) {
    if item.is_mandatory() {
        attributes.push_str("mandatory ");
    }
    if item.is_auto_created() {
        attributes.push_str("autocreated ");
    }
    if item.is_protected() {
        attributes.push_str("protected ");
    }
}

fn add_on_parent_version<T: ItemDefinitionInterface + ?Sized>(
    attributes: &mut String,
    item: &T,
) -> Result<(), Thrown> {
    let action = item.get_on_parent_version();
    if action != OnParentVersionAction::COPY {
        attributes.push_str(OnParentVersionAction::name_from_value(action)?);
        attributes.push(' ');
    }
    Ok(())
}

fn name_of(name: Option<String>) -> Result<String, Thrown> {
    name.ok_or_else(|| {
        Thrown::new(
            "TypeError",
            "str_contains(): Argument #1 ($haystack) must be of type string, null given",
            0,
        )
    })
}

/// `$text` in a condition.
fn truthy(text: Option<String>) -> Option<String> {
    text.filter(|text| !matches!(text.as_str(), "" | "0"))
}

fn text_of(value: &Value) -> Result<String, Thrown> {
    to_string(value).map(|text| text.to_string_lossy().into_owned())
}
