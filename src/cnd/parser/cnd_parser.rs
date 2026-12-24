//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/CND/Parser/CndParser.php

use std::mem;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::PropertyType;
use php2rs_phpcr_phpcr::node_type::{
    NodeDefinitionTemplateInterface, NodeTypeManagerInterface, NodeTypeTemplateInterface,
    PropertyDefinitionTemplateInterface,
};
use php2rs_phpcr_phpcr::version::OnParentVersionAction;

use super::AbstractParser;
use crate::cnd::exception::ParserException;
use crate::cnd::reader::{BufferReader, FileReader, ReaderInterface};
use crate::cnd::scanner::context::DefaultScannerContextWithoutSpacesAndComments;
use crate::cnd::scanner::{GenericScanner, GenericToken};

// Attributes of node types.
const ORDERABLE: &[&str] = &["o", "ord", "orderable"];
const MIXIN: &[&str] = &["m", "mix", "mixin"];
const ABSTRACT: &[&str] = &["a", "abs", "abstract"];
const NOQUERY: &[&str] = &["noquery", "nq"];
const QUERY: &[&str] = &["query", "q"];
const PRIMARYITEM: &[&str] = &["primaryitem", "!"];

// Attributes of properties and child nodes.
const PRIMARY: &[&str] = &["!", "pri", "primary"];
const AUTOCREATED: &[&str] = &["a", "aut", "autocreated"];
const MANDATORY: &[&str] = &["m", "man", "mandatory"];
const PROTECTED: &[&str] = &["p", "pro", "protected"];
const OPV: &[&str] = &[
    "COPY",
    "VERSION",
    "INITIALIZE",
    "COMPUTE",
    "IGNORE",
    "ABORT",
];

// Attributes of properties.
const PROPERTY_TYPES: &[&str] = &[
    "STRING",
    "BINARY",
    "LONG",
    "DOUBLE",
    "BOOLEAN",
    "DATE",
    "NAME",
    "PATH",
    "REFERENCE",
    "WEAKREFERENCE",
    "DECIMAL",
    "URI",
    "UNDEFINED",
    "*",
    "?",
];
const MULTIPLE: &[&str] = &["*", "mul", "multiple"];
const QUERYOPS: &[&str] = &["qop", "queryops"];
const NOFULLTEXT: &[&str] = &["nof", "nofulltext"];
const NOQUERYORDER: &[&str] = &["nqord", "noqueryorder"];

// Attributes of child nodes. "multiple" is Jackrabbit's name for same-name
// siblings.
const SNS: &[&str] = &["*", "sns", "multiple"];

const IDENTIFIER: i64 = GenericToken::TK_IDENTIFIER;
const SYMBOL: i64 = GenericToken::TK_SYMBOL;

/// What a CND text declares, in the order of the text.
#[derive(Debug, Clone, Default)]
pub struct CndDefinitions {
    /// Prefix and URI of each namespace.
    pub namespaces: Vec<(String, String)>,
    /// Name and template of each node type.
    pub node_types: Vec<(String, Arc<dyn NodeTypeTemplateInterface>)>,
}

/// Parser for the CND files of JCR 2.0.
///
/// Upstream's restrictions are the same here:
///
/// - the file must have UTF-8 text
/// - the attribute `queryops` always gives an error
/// - `*` and `?` as a property type, and `?` as a primary type of a child
///   node, are errors
/// - no variants other than `?` for super types, default values, value
///   constraints and the primary item
#[derive(Debug)]
pub struct CndParser {
    parser: AbstractParser,
    node_type_manager: Arc<dyn NodeTypeManagerInterface>,
    definitions: CndDefinitions,
}

impl CndParser {
    /// A parser that gets its templates from `node_type_manager`.
    pub fn new(node_type_manager: Arc<dyn NodeTypeManagerInterface>) -> Self {
        Self {
            parser: AbstractParser::default(),
            node_type_manager,
            definitions: CndDefinitions::default(),
        }
    }

    /// Parse the file. The result also has the definitions of earlier calls.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when the file does not exist, and the
    /// errors of [`parse_string`](Self::parse_string).
    pub fn parse_file(&mut self, filename: &str) -> Result<CndDefinitions, Thrown> {
        self.parse(&mut FileReader::new(filename)?)
    }

    /// Parse the text. The result also has the definitions of earlier calls.
    ///
    /// # Errors
    ///
    /// `ScannerException` and `ParserException` for a text with errors, and
    /// the errors of the node type manager.
    pub fn parse_string(&mut self, cnd: &str) -> Result<CndDefinitions, Thrown> {
        self.parse(&mut BufferReader::new(cnd))
    }

    fn parse(&mut self, reader: &mut dyn ReaderInterface) -> Result<CndDefinitions, Thrown> {
        let mut scanner = GenericScanner::new(DefaultScannerContextWithoutSpacesAndComments::new());
        self.parser.token_queue = scanner.scan(reader)?;
        while !self.parser.token_queue.is_eof() {
            while self.is_symbol("<") {
                self.parse_namespace_mapping()?;
            }
            if !self.parser.token_queue.is_eof() {
                self.parse_node_type()?;
            }
        }
        Ok(self.definitions.clone())
    }

    /// `NamespaceMapping ::= '<' Prefix '=' Uri '>'`
    fn parse_namespace_mapping(&mut self) -> Result<(), Thrown> {
        self.expect_symbol("<")?;
        let prefix = self.parse_cnd_string()?;
        self.expect_symbol("=")?;
        let uri = self.parser.expect_token(GenericToken::TK_STRING, None)?;
        let uri = without_quotes(uri.get_data().as_bytes());
        self.expect_symbol(">")?;
        set(&mut self.definitions.namespaces, prefix, uri);
        Ok(())
    }

    /// `NodeTypeDef ::= NodeTypeName [Supertypes] [NodeTypeAttribute
    /// {NodeTypeAttribute}] {PropertyDef | ChildNodeDef}`
    fn parse_node_type(&mut self) -> Result<(), Thrown> {
        let node_type = self.node_type_manager.create_node_type_template(None)?;
        self.expect_symbol("[")?;
        let name = self.parse_cnd_string()?;
        self.expect_symbol("]")?;
        node_type.set_name(&name);

        if self.is_symbol(">") {
            self.parse_supertypes(&*node_type)?;
        }
        self.parse_node_type_attributes(&*node_type)?;
        self.parse_children_and_attributes(&*node_type)?;

        let name = node_type.get_name().unwrap_or(name);
        set(&mut self.definitions.node_types, name, node_type);
        Ok(())
    }

    /// `Supertypes ::= '>' (StringList | '?')`
    fn parse_supertypes(
        &mut self,
        node_type: &dyn NodeTypeTemplateInterface,
    ) -> Result<(), Thrown> {
        self.expect_symbol(">")?;
        let names = self.parse_list_or_variant()?;
        node_type.set_declared_super_type_names(&names);
        Ok(())
    }

    /// `NodeTypeAttribute ::= Orderable | Mixin | Abstract | Query |
    /// PrimaryItem`
    fn parse_node_type_attributes(
        &mut self,
        node_type: &dyn NodeTypeTemplateInterface,
    ) -> Result<(), Thrown> {
        loop {
            if self.is_identifier(ORDERABLE) {
                node_type.set_orderable_child_nodes(true);
            } else if self.is_identifier(MIXIN) {
                node_type.set_mixin(true);
            } else if self.is_identifier(ABSTRACT) {
                node_type.set_abstract(true);
            } else if self.is_identifier(NOQUERY) {
                node_type.set_queryable(false);
            } else if self.is_identifier(QUERY) {
                node_type.set_queryable(true);
            } else if self.is_identifier(PRIMARYITEM) {
                self.parser.token_queue.next();
                let name = self.parse_cnd_string()?;
                node_type.set_primary_item_name(&name);
                continue;
            } else {
                return Ok(());
            }
            self.parser.token_queue.next();
        }
    }

    fn parse_children_and_attributes(
        &mut self,
        node_type: &dyn NodeTypeTemplateInterface,
    ) -> Result<(), Thrown> {
        loop {
            if self.is_symbol("-") {
                self.parse_prop_def(node_type)?;
            } else if self.is_symbol("+") {
                self.parse_child_node_def(node_type)?;
            } else {
                return Ok(());
            }
        }
    }

    /// `PropertyDef ::= '-' PropertyName [PropertyType] [DefaultValues]
    /// [PropertyAttribute {PropertyAttribute}] [ValueConstraints]`
    fn parse_prop_def(&mut self, node_type: &dyn NodeTypeTemplateInterface) -> Result<(), Thrown> {
        self.expect_symbol("-")?;

        let property = self
            .node_type_manager
            .create_property_definition_template()?;
        property.set_auto_created(false);
        property.set_mandatory(false);
        property.set_multiple(false);
        property.set_on_parent_version(OnParentVersionAction::COPY);
        property.set_protected(false);
        property.set_required_type(PropertyType::STRING);
        property.set_full_text_searchable(true);
        property.set_query_orderable(true);
        node_type
            .get_property_definition_templates()
            .push(Arc::clone(&property) as _);

        let name = self.parse_name_or_star()?;
        property.set_name(&name);
        if self.take_symbol("(") {
            self.parse_property_type(&*property)?;
        }
        if self.take_symbol("=") {
            let values: Vec<Value> = self
                .parse_list_or_variant()?
                .into_iter()
                .map(Value::from)
                .collect();
            property.set_default_values(&values);
        }
        self.parse_property_attributes(node_type, &*property)?;

        // A constraint, and not the namespace mapping of the next part:
        // there, "=" is the token after the next one.
        let is_mapping = self
            .parser
            .token_queue
            .peek(2)
            .is_some_and(|token| token.get_data().as_bytes() == b"=");
        let is_constraint = self
            .parser
            .token_queue
            .peek(0)
            .is_some_and(|token| token.get_data().as_bytes() == b"<");
        if is_constraint && !is_mapping {
            // ValueConstraints ::= '<' (StringList | '?')
            self.expect_symbol("<")?;
            let constraints = self.parse_list_or_variant()?;
            property.set_value_constraints(&constraints);
        }
        Ok(())
    }

    /// `PropertyType ::= '(' ('STRING' | … | 'UNDEFINED' | '*' | '?') ')'`
    fn parse_property_type(
        &mut self,
        property: &dyn PropertyDefinitionTemplateInterface,
    ) -> Result<(), Thrown> {
        let is_type = self.parser.check_token_in(IDENTIFIER, PROPERTY_TYPES, true);
        let name = self.take_data()?;
        if !is_type {
            return Err(ParserException::at_token(
                &mut self.parser.token_queue,
                &format!("Invalid property type: {name}"),
            ));
        }
        self.expect_symbol(")")?;
        property.set_required_type(PropertyType::value_from_name(&name)?);
        Ok(())
    }

    /// `PropertyAttribute ::= Autocreated | Mandatory | Protected | Opv |
    /// Multiple | QueryOps | NoFullText | NoQueryOrder`
    fn parse_property_attributes(
        &mut self,
        parent_type: &dyn NodeTypeTemplateInterface,
        property: &dyn PropertyDefinitionTemplateInterface,
    ) -> Result<(), Thrown> {
        let mut opv_seen = false;
        loop {
            if self.is_identifier(PRIMARY) {
                parent_type.set_primary_item_name(&property.get_name().unwrap_or_default());
            } else if self.is_identifier(AUTOCREATED) {
                property.set_auto_created(true);
            } else if self.is_identifier(MANDATORY) {
                property.set_mandatory(true);
            } else if self.is_identifier(PROTECTED) {
                property.set_protected(true);
            } else if self.is_identifier(MULTIPLE)
                || self.parser.check_token_in(SYMBOL, MULTIPLE, false)
            {
                property.set_multiple(true);
            } else if self.is_identifier(QUERYOPS) {
                let operators = self.parse_query_ops_attribute()?;
                property.set_available_query_operators(&operators);
            } else if self.is_identifier(NOFULLTEXT) {
                property.set_full_text_searchable(false);
            } else if self.is_identifier(NOQUERYORDER) {
                property.set_query_orderable(false);
            } else if self.is_identifier(OPV) {
                if opv_seen {
                    return Err(ParserException::at_token(
                        &mut self.parser.token_queue,
                        &format!(
                            "More than one on parent version action specified on property {}",
                            property.get_name().unwrap_or_default()
                        ),
                    ));
                }
                let action = self.take_data()?;
                property.set_on_parent_version(OnParentVersionAction::value_from_name(&action)?);
                opv_seen = true;
                continue;
            } else {
                return Ok(());
            }
            self.parser.token_queue.next();
        }
    }

    /// `ChildNodeDef ::= '+' NodeName [RequiredTypes] [DefaultType]
    /// [NodeAttribute {NodeAttribute}]`
    fn parse_child_node_def(
        &mut self,
        node_type: &dyn NodeTypeTemplateInterface,
    ) -> Result<(), Thrown> {
        self.expect_symbol("+")?;
        let child_type = self.node_type_manager.create_node_definition_template()?;
        node_type
            .get_node_definition_templates()
            .push(Arc::clone(&child_type) as _);

        let name = self.parse_name_or_star()?;
        child_type.set_name(&name);
        if self.take_symbol("(") {
            if self.take_symbol("?") {
                self.expect_symbol(")")?;
                // Upstream gives the string "?" to a parameter of type array.
                return Err(Thrown::new(
                    "TypeError",
                    "PHPCR\\NodeType\\NodeDefinitionTemplateInterface::\
                     setRequiredPrimaryTypeNames(): Argument #1 ($requiredPrimaryTypeNames) \
                     must be of type array, string given",
                    0,
                ));
            }
            let names = self.parse_cnd_string_list()?;
            self.expect_symbol(")")?;
            child_type.set_required_primary_type_names(&names);
        }
        if self.take_symbol("=") {
            let name = self.parse_cnd_string()?;
            child_type.set_default_primary_type_name(Some(&name));
        }
        self.parse_child_node_attributes(node_type, &*child_type)
    }

    /// `NodeAttribute ::= Autocreated | Mandatory | Protected | Opv | Sns`
    fn parse_child_node_attributes(
        &mut self,
        parent_type: &dyn NodeTypeTemplateInterface,
        child_type: &dyn NodeDefinitionTemplateInterface,
    ) -> Result<(), Thrown> {
        loop {
            if self.is_identifier(PRIMARY) {
                parent_type.set_primary_item_name(&child_type.get_name().unwrap_or_default());
            } else if self.is_identifier(AUTOCREATED) {
                child_type.set_auto_created(true);
            } else if self.is_identifier(MANDATORY) {
                child_type.set_mandatory(true);
            } else if self.is_identifier(PROTECTED) {
                child_type.set_protected(true);
            } else if self.is_identifier(SNS) {
                child_type.set_same_name_siblings(true);
            } else if self.is_identifier(OPV) {
                let action = self.take_data()?;
                child_type.set_on_parent_version(OnParentVersionAction::value_from_name(&action)?);
                continue;
            } else {
                return Ok(());
            }
            self.parser.token_queue.next();
        }
    }

    /// `'?'`, a variant, or a list of strings.
    fn parse_list_or_variant(&mut self) -> Result<Vec<String>, Thrown> {
        if self.take_symbol("?") {
            Ok(vec!["?".to_owned()])
        } else {
            self.parse_cnd_string_list()
        }
    }

    fn parse_name_or_star(&mut self) -> Result<String, Thrown> {
        if self.take_symbol("*") {
            Ok("*".to_owned())
        } else {
            self.parse_cnd_string()
        }
    }

    /// `StringList ::= String {',' String}`
    fn parse_cnd_string_list(&mut self) -> Result<Vec<String>, Thrown> {
        let mut strings = vec![self.parse_cnd_string()?];
        while self.take_symbol(",") {
            strings.push(self.parse_cnd_string()?);
        }
        Ok(strings)
    }

    /// A string: in quotes, or identifiers with `:` and `_` between them.
    fn parse_cnd_string(&mut self) -> Result<String, Thrown> {
        let mut string = String::new();
        let mut last_type = None;
        while let Some(token) = self.parser.token_queue.peek(0) {
            let data = token.get_data().as_bytes();
            let r#type = token.get_type();
            match r#type {
                GenericToken::TK_STRING => {
                    let string = without_quotes(data);
                    self.parser.token_queue.next();
                    return Ok(string);
                }
                // Two identifiers have white space between them.
                IDENTIFIER if last_type != Some(IDENTIFIER) => {}
                SYMBOL if matches!(data, b"_" | b":") => {}
                _ => break,
            }
            string.push_str(&String::from_utf8_lossy(data));
            last_type = Some(r#type);
            self.parser.token_queue.next();
        }
        if string.is_empty() {
            let found = self
                .parser
                .token_queue
                .peek(0)
                .map(|token| token.get_data().to_string_lossy().into_owned())
                .ok_or_else(|| no_token("getData", "false"))?;
            return Err(ParserException::at_token(
                &mut self.parser.token_queue,
                &format!("Expected CND string, found '{found}': "),
            ));
        }
        Ok(string)
    }

    /// `QueryOps ::= ('queryops' | 'qop') (('\'' Operator {',' Operator}
    /// '\'') | '?')`
    ///
    /// Upstream does not go to the token after `queryops`, and so this is
    /// always an error.
    fn parse_query_ops_attribute(&mut self) -> Result<Vec<String>, Thrown> {
        let mut operators = Vec::new();
        loop {
            operators.push(self.parse_query_operator()?.to_owned());
            if !self.take_symbol(",") {
                return Ok(operators);
            }
        }
    }

    fn parse_query_operator(&mut self) -> Result<&'static str, Thrown> {
        let queue = &mut self.parser.token_queue;
        let data = |offset| {
            queue
                .peek(offset)
                .map(|token| token.get_data().as_bytes())
                .ok_or_else(|| no_token("getData", "false"))
        };
        let operator = match (data(0)?, data(1)?) {
            (b"<", b">") | (b">", b"=") => ">=",
            (b"<", b"=") => "<=",
            (b"<", _) => "<",
            (b">", _) => ">",
            (b"=", _) => "=",
            (b"LIKE", _) => "LIKE",
            _ => {
                return Err(Thrown::new(
                    "TypeError",
                    "strlen(): Argument #1 ($string) must be of type string, false given",
                    0,
                ));
            }
        };
        queue.next();
        if matches!(operator, "<=" | ">=") {
            queue.next();
        }
        Ok(operator)
    }

    fn is_symbol(&self, symbol: &str) -> bool {
        self.parser.check_token(SYMBOL, Some(symbol), false)
    }

    fn is_identifier(&self, names: &[&str]) -> bool {
        self.parser.check_token_in(IDENTIFIER, names, false)
    }

    fn take_symbol(&mut self, symbol: &str) -> bool {
        self.parser
            .check_and_expect_token(SYMBOL, Some(symbol))
            .is_some()
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<(), Thrown> {
        self.parser.expect_token(SYMBOL, Some(symbol)).map(drop)
    }

    /// `$this->tokenQueue->get()->getData()`.
    fn take_data(&mut self) -> Result<String, Thrown> {
        self.parser
            .token_queue
            .get(1)
            .map(|token| token.get_data().to_string_lossy().into_owned())
            .ok_or_else(|| no_token("getData", "null"))
    }
}

fn no_token(method: &str, given: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!("Call to a member function {method}() on {given}"),
        0,
    )
}

/// `substr($text, 1, -1)`.
fn without_quotes(text: &[u8]) -> String {
    let end = text.len().saturating_sub(1).max(1);
    String::from_utf8_lossy(text.get(1..end).unwrap_or_default()).into_owned()
}

/// `$array[$key] = $value`.
fn set<T>(array: &mut Vec<(String, T)>, key: String, value: T) {
    match array.iter_mut().find(|(known, _)| *known == key) {
        Some(entry) => drop(mem::replace(&mut entry.1, value)),
        None => array.push((key, value)),
    }
}
