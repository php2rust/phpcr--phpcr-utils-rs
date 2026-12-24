//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Helper/PhpcrHelper.php

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_phpcr_phpcr::query::QueryInterface;
use php2rs_phpcr_phpcr::{NodeInterface, SessionInterface};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::helper::helper_set::HelperInterface;
use symfony_console::output::output::OutputInterface;

use crate::console::error;
use crate::print_r::print_r;

type ApplyFn =
    dyn Fn(&Arc<dyn SessionInterface>, &Arc<dyn NodeInterface>) -> Result<(), Thrown> + Send + Sync;

/// A closure that changes a node: it gets the session and the node.
#[derive(Clone)]
pub struct NodeClosure(Arc<ApplyFn>);

impl NodeClosure {
    /// The closure that calls `apply`.
    pub fn new(
        apply: impl Fn(&Arc<dyn SessionInterface>, &Arc<dyn NodeInterface>) -> Result<(), Thrown>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self(Arc::new(apply))
    }

    /// The closure as the value of the option `--apply-closure`.
    pub fn into_value(self) -> Value {
        Value::new_object(self)
    }
}

impl fmt::Debug for NodeClosure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Closure")
    }
}

impl PhpObject for NodeClosure {
    fn class(&self) -> &'static str {
        "Closure"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// The changes that [`PhpcrHelper::process_node`] makes.
#[derive(Debug, Clone, Default)]
pub struct NodeOperations {
    /// `name=value` of the properties to set.
    pub set_prop: Vec<String>,
    /// The names of the properties to remove.
    pub remove_prop: Vec<String>,
    /// The mixins to add.
    pub add_mixins: Vec<String>,
    /// The mixins to remove.
    pub remove_mixins: Vec<String>,
    /// The closures to call: a [`NodeClosure`] as a value, or the text of a
    /// closure that the helper knows.
    pub apply_closures: Vec<Value>,
    /// Write the properties of the node at the end.
    pub dump: bool,
}

/// The methods that a subclass of [`PhpcrHelper`] overrides.
pub trait PhpcrHelperOverrides: Send + Sync {
    /// Instead of [`PhpcrHelper::process_node`].
    ///
    /// # Errors
    ///
    /// The errors of the node and the output.
    fn process_node(
        &self,
        helper: &PhpcrHelper,
        output: &mut dyn OutputInterface,
        node: &Arc<dyn NodeInterface>,
        operations: &NodeOperations,
    ) -> Result<()> {
        helper.parent_process_node(output, node, operations)
    }
}

/// Gives the commands the session, and changes nodes for them.
pub struct PhpcrHelper {
    session: Arc<dyn SessionInterface>,
    closures: HashMap<String, NodeClosure>,
    overrides: Option<Box<dyn PhpcrHelperOverrides>>,
}

impl fmt::Debug for PhpcrHelper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PhpcrHelper")
            .field("session", &self.session)
            .field("closures", &self.closures)
            .finish_non_exhaustive()
    }
}

impl PhpcrHelper {
    /// The helper for a session.
    pub fn new(session: Arc<dyn SessionInterface>) -> Self {
        Self {
            session,
            closures: HashMap::new(),
            overrides: None,
        }
    }

    /// The helper of a subclass.
    pub fn with_overrides(
        session: Arc<dyn SessionInterface>,
        overrides: impl PhpcrHelperOverrides + 'static,
    ) -> Self {
        Self {
            overrides: Some(Box::new(overrides)),
            ..Self::new(session)
        }
    }

    /// Give a text of the option `--apply-closure` a meaning.
    ///
    /// PHP runs the text as PHP code. Here, the program tells the helper
    /// which closure a text stands for.
    #[must_use]
    pub fn with_closure(mut self, text: &str, closure: NodeClosure) -> Self {
        self.closures.insert(text.to_owned(), closure);
        self
    }

    /// The session.
    pub fn get_session(&self) -> Arc<dyn SessionInterface> {
        Arc::clone(&self.session)
    }

    /// Change the node.
    ///
    /// # Errors
    ///
    /// The errors of the node and the output, and a `RuntimeException` for
    /// the text of a closure that the helper does not know.
    pub fn process_node(
        &self,
        output: &mut dyn OutputInterface,
        node: &Arc<dyn NodeInterface>,
        operations: &NodeOperations,
    ) -> Result<()> {
        match &self.overrides {
            Some(overrides) => overrides.process_node(self, output, node, operations),
            None => self.parent_process_node(output, node, operations),
        }
    }

    /// [`process_node`](Self::process_node) as a subclass calls it of its
    /// parent.
    ///
    /// # Errors
    ///
    /// Those of [`process_node`](Self::process_node).
    pub fn parent_process_node(
        &self,
        output: &mut dyn OutputInterface,
        node: &Arc<dyn NodeInterface>,
        operations: &NodeOperations,
    ) -> Result<()> {
        for set in &operations.set_prop {
            let mut parts = set.split('=');
            let name = parts.next().unwrap_or_default();
            // Without a value, PHP gives a warning and removes the property.
            let value = parts.next();
            output.writeln(&format!(
                "<comment> > Setting property </comment>{name}<comment> to </comment>{}",
                value.unwrap_or_default()
            ))?;
            let value = value.map_or(Value::Null, Value::from);
            node.set_property(name, &value, None)
                .map_err(ConsoleError::Thrown)?;
        }

        for unset in &operations.remove_prop {
            output.writeln(&format!("<comment> > Unsetting property </comment>{unset}"))?;
            node.set_property(unset, &Value::Null, None)
                .map_err(ConsoleError::Thrown)?;
        }

        for add_mixin in &operations.add_mixins {
            output.writeln(&format!("<comment> > Adding mixin </comment>{add_mixin}"))?;
            node.add_mixin(add_mixin).map_err(ConsoleError::Thrown)?;
        }

        for remove_mixin in &operations.remove_mixins {
            output.writeln(&format!(
                "<comment> > Removing mixin </comment>{remove_mixin}"
            ))?;
            node.remove_mixin(remove_mixin)
                .map_err(ConsoleError::Thrown)?;
        }

        for closure in &operations.apply_closures {
            let closure = self.closure(output, closure)?;
            (closure.0)(&self.session, node).map_err(ConsoleError::Thrown)?;
        }

        if operations.dump {
            dump(output, &**node)?;
        }
        Ok(())
    }

    /// The closure of an option value, after the line that announces it.
    fn closure(&self, output: &mut dyn OutputInterface, value: &Value) -> Result<NodeClosure> {
        if let Value::Object(object) = value
            && let Some(closure) = object.downcast_ref::<NodeClosure>()
        {
            output.writeln("<comment> > Applying closure</comment>")?;
            return Ok(closure.clone());
        }
        let text = value.to_php_string_or_stringable().unwrap_or_default();
        let shown = match text.as_bytes() {
            long if long.len() > 75 => {
                format!(
                    "{}...",
                    String::from_utf8_lossy(long.get(..72).unwrap_or(long))
                )
            }
            short => String::from_utf8_lossy(short).into_owned(),
        };
        output.writeln(&format!("<comment> > Applying closure: {shown}</comment>"))?;
        let text = text.to_string_lossy();
        self.closures.get(&*text).cloned().ok_or_else(|| {
            error(
                "RuntimeException",
                format!(
                    "The helper has no closure for \"{text}\". Register it with PhpcrHelper::with_closure()."
                ),
            )
        })
    }

    /// The query `sql` in `language`.
    ///
    /// # Errors
    ///
    /// The errors of the query manager, and an `Exception` for a language
    /// that it does not support.
    pub fn create_query(
        &self,
        language: &str,
        sql: &str,
    ) -> Result<Arc<dyn QueryInterface>, Thrown> {
        let language = self.validate_query_language(language)?;
        let query_manager = self.session.get_workspace()?.get_query_manager()?;
        query_manager.create_query(sql, &language)
    }

    /// The name that the query manager has for the language, which can have
    /// other upper and lower case letters.
    ///
    /// # Errors
    ///
    /// Those of [`create_query`](Self::create_query).
    pub fn validate_query_language(&self, language: &str) -> Result<String, Thrown> {
        let query_manager = self.session.get_workspace()?.get_query_manager()?;
        let languages = query_manager.get_supported_query_languages()?;
        languages
            .iter()
            .find(|known| known.eq_ignore_ascii_case(language))
            .cloned()
            .ok_or_else(|| {
                Thrown::new(
                    "Exception",
                    format!(
                        "Query language \"{language}\" not supported, available query languages: {}",
                        languages.join(",")
                    ),
                    0,
                )
            })
    }
}

impl HelperInterface for PhpcrHelper {
    fn get_name(&self) -> &'static str {
        "phpcr"
    }
}

/// Write the properties of the node.
fn dump(output: &mut dyn OutputInterface, node: &dyn NodeInterface) -> Result<()> {
    output.writeln("<info>Node dump: </info>")?;
    for entry in node.get_properties(None).map_err(ConsoleError::Thrown)? {
        let (_, property) = entry.map_err(ConsoleError::Thrown)?;
        let value = property.get_value().map_err(ConsoleError::Thrown)?;
        output.writeln(&format!(
            "<comment> - {} = </comment>{}",
            property.get_name().map_err(ConsoleError::Thrown)?,
            String::from_utf8_lossy(&print_r(&value))
        ))?;
    }
    Ok(())
}
