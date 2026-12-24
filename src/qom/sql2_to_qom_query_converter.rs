//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/QOM/Sql2ToQomQueryConverter.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::numeric::is_numeric;
use php2rs_compatibility_tools::value::ops::{to_float, to_int};
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::exception::is_a;
use php2rs_phpcr_phpcr::query::InvalidQueryException;
use php2rs_phpcr_phpcr::query::qom::{
    ColumnInterface, ConstraintInterface, DynamicOperandInterface, JoinConditionInterface,
    OrderingInterface, PropertyValueInterface, QueryObjectModelFactoryInterface,
    QueryObjectModelInterface, SourceInterface, StaticOperandInterface,
    query_object_model_constants_interface as constants,
};
use php2rs_phpcr_phpcr::{ExceptionClass, PropertyType};

use super::Sql2Scanner;
use crate::{ValueConverter, dates};

/// Makes a query object model from an SQL2 query.
#[derive(Debug)]
pub struct Sql2ToQomQueryConverter {
    factory: Arc<dyn QueryObjectModelFactoryInterface>,
    value_converter: ValueConverter,
}

impl Sql2ToQomQueryConverter {
    /// A converter that makes the parts of the query with `factory`.
    pub fn new(
        factory: Arc<dyn QueryObjectModelFactoryInterface>,
        value_converter: Option<ValueConverter>,
    ) -> Self {
        Self {
            factory,
            value_converter: value_converter.unwrap_or_default(),
        }
    }

    /// The query object model for the query.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for a query with errors, and the errors of the
    /// factory.
    pub fn parse(&self, sql2: &str) -> Result<Arc<dyn QueryObjectModelInterface>, Thrown> {
        self.parser(sql2)?.parse()
    }

    /// The parser for the parts of `sql2`.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` when the text cannot be split into tokens.
    pub fn parser<'a>(&'a self, sql2: &'a str) -> Result<Sql2Parser<'a>, Thrown> {
        Ok(Sql2Parser {
            factory: &*self.factory,
            value_converter: &self.value_converter,
            scanner: Sql2Scanner::new(sql2)?,
            sql2,
            selectors: Vec::new(),
        })
    }
}

/// Selector (when there is one), property and column name.
pub type ColumnData = (Option<String>, String, String);

/// Parses the parts of one query.
///
/// In PHP, a parser for a statement of its own (such as an `UPDATE`) extends
/// `Sql2ToQomQueryConverter` and calls its protected methods. Here, it takes
/// this parser from [`Sql2ToQomQueryConverter::parser`]. It reads its own
/// tokens from [`scanner`](Self::scanner), and calls the methods for the
/// parts that all statements have.
#[derive(Debug)]
pub struct Sql2Parser<'a> {
    factory: &'a dyn QueryObjectModelFactoryInterface,
    value_converter: &'a ValueConverter,
    /// The tokens that are not read yet.
    pub scanner: Sql2Scanner,
    sql2: &'a str,
    /// The names of the selectors. When there is one, it is implicit.
    selectors: Vec<String>,
}

impl Sql2Parser<'_> {
    fn parse(mut self) -> Result<Arc<dyn QueryObjectModelInterface>, Thrown> {
        let mut source = None;
        let mut columns = Vec::new();
        let mut constraint = None;
        let mut orderings = Vec::new();
        loop {
            match self.next().to_ascii_uppercase().as_str() {
                "" => break,
                "SELECT" => {
                    self.expect(&["SELECT"])?;
                    columns = self.scan_columns();
                }
                "FROM" => {
                    self.expect(&["FROM"])?;
                    source = Some(self.parse_source()?);
                }
                "WHERE" => {
                    self.expect(&["WHERE"])?;
                    constraint = Some(self.parse_constraint()?);
                }
                "ORDER" => {
                    self.expect(&["ORDER", "BY"])?;
                    orderings = self.parse_orderings()?;
                }
                _ => {
                    return Err(InvalidQueryException::thrown(format!(
                        "Error parsing query, unknown query part \"{}\" in: {}",
                        self.next(),
                        self.sql2
                    )));
                }
            }
        }
        let source = source.ok_or_else(|| {
            InvalidQueryException::thrown(format!(
                "Invalid query, source could not be determined: {}",
                self.sql2
            ))
        })?;
        let columns: Vec<Arc<dyn ColumnInterface>> = columns
            .into_iter()
            .map(|column| self.build_column(column))
            .collect::<Result<_, _>>()?;
        self.factory
            .create_query(&source, constraint.as_ref(), &orderings, &columns)
    }

    /// `Source ::= Selector | Join`
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for a query with errors, and the errors of the
    /// factory.
    pub fn parse_source(&mut self) -> Result<Arc<dyn SourceInterface>, Thrown> {
        let mut left = self.parse_selector()?;
        while ["JOIN", "INNER", "RIGHT", "LEFT"]
            .iter()
            .any(|word| self.next_is(word))
        {
            let join_type = self.parse_join_type()?;
            let right = self.parse_selector()?;
            let condition = self.parse_join_condition()?;
            left = self.factory.join(&left, &right, join_type, &condition)?;
        }
        Ok(left)
    }

    /// `Selector ::= nodeTypeName ['AS' selectorName]`
    fn parse_selector(&mut self) -> Result<Arc<dyn SourceInterface>, Thrown> {
        let node_type = self.fetch_without_brackets();
        let name = if self.next_is("AS") {
            self.scanner.fetch_next_token();
            self.scanner.fetch_next_token()
        } else {
            node_type.clone()
        };
        if self.selectors.contains(&name) {
            return Err(InvalidQueryException::thrown(format!(
                "Selector {name} is already in use"
            )));
        }
        self.selectors.push(name.clone());
        Ok(self.factory.selector(&name, &node_type)?)
    }

    /// `JoinType ::= Inner | LeftOuter | RightOuter`
    fn parse_join_type(&mut self) -> Result<&'static str, Thrown> {
        match self.scanner.fetch_next_token().as_str() {
            "JOIN" => Ok(constants::JCR_JOIN_TYPE_INNER),
            "INNER" => {
                self.scanner.fetch_next_token();
                Ok(constants::JCR_JOIN_TYPE_INNER)
            }
            "LEFT" => {
                self.expect(&["OUTER", "JOIN"])?;
                Ok(constants::JCR_JOIN_TYPE_LEFT_OUTER)
            }
            "RIGHT" => {
                self.expect(&["OUTER", "JOIN"])?;
                Ok(constants::JCR_JOIN_TYPE_RIGHT_OUTER)
            }
            _ => Err(self.syntax_error("Expected JOIN, INNER JOIN, RIGHT JOIN or LEFT JOIN")),
        }
    }

    /// `JoinCondition ::= EquiJoinCondition | SameNodeJoinCondition |
    /// ChildNodeJoinCondition | DescendantNodeJoinCondition`
    fn parse_join_condition(&mut self) -> Result<Arc<dyn JoinConditionInterface>, Thrown> {
        self.expect(&["ON"])?;
        if self.next_is("ISSAMENODE") {
            self.expect(&["ISSAMENODE", "("])?;
            let selector1 = self.fetch_without_brackets();
            self.expect(&[","])?;
            let selector2 = self.fetch_without_brackets();
            let path = if self.next_is(",") {
                self.scanner.fetch_next_token();
                Some(self.parse_path()?)
            } else {
                None
            };
            self.expect(&[")"])?;
            return Ok(self.factory.same_node_join_condition(
                &selector1,
                &selector2,
                path.as_deref(),
            )?);
        }
        if self.next_is("ISCHILDNODE") {
            let (child, parent) = self.parse_two_selectors("ISCHILDNODE")?;
            return Ok(self.factory.child_node_join_condition(&child, &parent)?);
        }
        if self.next_is("ISDESCENDANTNODE") {
            let (descendant, ancestor) = self.parse_two_selectors("ISDESCENDANTNODE")?;
            return Ok(self
                .factory
                .descendant_node_join_condition(&descendant, &ancestor)?);
        }
        let (selector1, property1) = self.parse_property_of_selector()?;
        self.expect(&["="])?;
        let (selector2, property2) = self.parse_property_of_selector()?;
        Ok(self
            .factory
            .equi_join_condition(&selector1, &property1, &selector2, &property2)?)
    }

    fn parse_two_selectors(&mut self, function: &str) -> Result<(String, String), Thrown> {
        self.expect(&[function, "("])?;
        let first = self.fetch_without_brackets();
        self.expect(&[","])?;
        let second = self.fetch_without_brackets();
        self.expect(&[")"])?;
        Ok((first, second))
    }

    /// `Constraint ::= And | Or | Not | Comparison | PropertyExistence |
    /// FullTextSearch | SameNode | ChildNode | DescendantNode`, by precedence
    /// climbing.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for a query with errors, and the errors of the
    /// factory.
    pub fn parse_constraint(&mut self) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        self.climb_constraint(None, 0)
    }

    fn climb_constraint(
        &mut self,
        left: Option<Arc<dyn ConstraintInterface>>,
        minimum: u8,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let mut left = match left {
            Some(left) => left,
            None => self.parse_primary_constraint()?,
        };
        while let Some(precedence) = self.next_precedence()
            && precedence >= minimum
        {
            self.scanner.fetch_next_token();
            let mut right = self.parse_primary_constraint()?;
            while let Some(next) = self.next_precedence()
                && next > precedence
            {
                right = self.climb_constraint(Some(right), next)?;
            }
            left = if precedence == AND {
                self.factory.and_constraint(&left, &right)?
            } else {
                self.factory.or_constraint(&left, &right)?
            };
        }
        Ok(left)
    }

    fn next_precedence(&self) -> Option<u8> {
        if self.next_is("OR") {
            Some(OR)
        } else if self.next_is("AND") {
            Some(AND)
        } else {
            None
        }
    }

    fn parse_primary_constraint(&mut self) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        if self.next_is("NOT") {
            self.expect(&["NOT"])?;
            let constraint = self.parse_primary_constraint()?;
            return Ok(self.factory.not_constraint(&constraint)?);
        }
        if self.next_is("(") {
            self.expect(&["("])?;
            let constraint = self.parse_constraint()?;
            self.expect(&[")"])?;
            return Ok(constraint);
        }
        if self.next_is("CONTAINS") {
            return self.parse_full_text_search();
        }
        if self.next_is("ISSAMENODE") {
            let (selector, path) = self.parse_path_constraint("ISSAMENODE")?;
            return Ok(self.factory.same_node(&selector, &path)?);
        }
        if self.next_is("ISCHILDNODE") {
            let (selector, path) = self.parse_path_constraint("ISCHILDNODE")?;
            return Ok(self.factory.child_node(&selector, &path)?);
        }
        if self.next_is("ISDESCENDANTNODE") {
            let (selector, path) = self.parse_path_constraint("ISDESCENDANTNODE")?;
            return Ok(self.factory.descendant_node(&selector, &path)?);
        }
        // `property IS …` or `selector.property IS …`
        if self.is_at(1, "IS") || (self.is_at(1, ".") && self.is_at(3, "IS")) {
            return self.parse_property_existence();
        }
        self.parse_comparison()
    }

    /// `Comparison ::= DynamicOperand Operator StaticOperand`
    fn parse_comparison(&mut self) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let operand1 = self.parse_dynamic_operand()?;
        let operator = self.parse_operator()?;
        let operand2 = self.parse_static_operand()?;
        Ok(self.factory.comparison(&operand1, operator, &operand2)?)
    }

    fn parse_operator(&mut self) -> Result<&'static str, Thrown> {
        let token = self.scanner.fetch_next_token().to_ascii_uppercase();
        Ok(match token.as_str() {
            "=" => constants::JCR_OPERATOR_EQUAL_TO,
            "<>" => constants::JCR_OPERATOR_NOT_EQUAL_TO,
            "<" => constants::JCR_OPERATOR_LESS_THAN,
            "<=" => constants::JCR_OPERATOR_LESS_THAN_OR_EQUAL_TO,
            ">" => constants::JCR_OPERATOR_GREATER_THAN,
            ">=" => constants::JCR_OPERATOR_GREATER_THAN_OR_EQUAL_TO,
            "LIKE" => constants::JCR_OPERATOR_LIKE,
            _ => return Err(self.syntax_error("operator expected")),
        })
    }

    /// `PropertyExistence ::= selectorName'.'propertyName 'IS' ['NOT']
    /// 'NULL'`
    fn parse_property_existence(&mut self) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let (selector, property) = self.parse_property_of_selector()?;
        self.expect(&["IS"])?;
        if self.next_is("NULL") {
            self.scanner.fetch_next_token();
            let existence: Arc<dyn ConstraintInterface> =
                self.factory.property_existence(&selector, &property)?;
            return Ok(self.factory.not_constraint(&existence)?);
        }
        self.expect(&["NOT", "NULL"])?;
        Ok(self.factory.property_existence(&selector, &property)?)
    }

    /// `FullTextSearch ::= 'CONTAINS(' ([selectorName'.']propertyName |
    /// selectorName'.*') ',' FullTextSearchExpression ')'`
    fn parse_full_text_search(&mut self) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        self.expect(&["CONTAINS", "("])?;
        let (selector, property) = self.parse_property_of_selector()?;
        self.expect(&[","])?;
        let expression = self.parse_literal_value()?;
        self.expect(&[")"])?;
        let expression = string_of(
            &expression,
            "PHPCR\\Query\\QOM\\QueryObjectModelFactoryInterface::fullTextSearch(): \
             Argument #3 ($fullTextSearchExpression)",
        )?;
        Ok(self
            .factory
            .full_text_search(&selector, Some(&property), &expression)?)
    }

    /// `function '(' [selectorName ','] Path ')'`
    fn parse_path_constraint(&mut self, function: &str) -> Result<(String, String), Thrown> {
        self.expect(&[function, "("])?;
        let selector = if self.is_at(1, ",") {
            let selector = self.scanner.fetch_next_token();
            self.expect(&[","])?;
            Some(selector)
        } else {
            None
        };
        let path = self.parse_path()?;
        self.expect(&[")"])?;
        let selector = match selector {
            Some(selector) => selector,
            None => self.implicit_selector()?,
        };
        Ok((selector, path))
    }

    /// `Path ::= '[' quotedPath ']' | '[' simplePath ']' | simplePath`
    fn parse_path(&mut self) -> Result<String, Thrown> {
        let path = self.parse_literal_value()?;
        let path = string_of(&path, "str_starts_with(): Argument #1 ($haystack)")?;
        Ok(without_brackets(path))
    }

    /// `StaticOperand ::= Literal | BindVariableValue`
    fn parse_static_operand(&mut self) -> Result<Arc<dyn StaticOperandInterface>, Thrown> {
        if self.next().starts_with('$') {
            let token = self.scanner.fetch_next_token();
            return Ok(self.factory.bind_variable(&token[1..])?);
        }
        let literal = self.parse_literal_value()?;
        Ok(self.factory.literal(&literal)?)
    }

    /// `DynamicOperand ::= PropertyValue | Length | NodeName | NodeLocalName |
    /// FullTextSearchScore | LowerCase | UpperCase`
    fn parse_dynamic_operand(&mut self) -> Result<Arc<dyn DynamicOperandInterface>, Thrown> {
        if self.next_is("LENGTH") {
            self.expect(&["LENGTH", "("])?;
            let value = self.parse_property_value()?;
            self.expect(&[")"])?;
            return Ok(self.factory.length(&value)?);
        }
        if self.next_is("NAME") {
            let selector = self.parse_selector_argument()?;
            return Ok(self.factory.node_name(&selector)?);
        }
        if self.next_is("LOCALNAME") {
            let selector = self.parse_selector_argument()?;
            return Ok(self.factory.node_local_name(&selector)?);
        }
        if self.next_is("SCORE") {
            let selector = self.parse_selector_argument()?;
            return Ok(self.factory.full_text_search_score(&selector)?);
        }
        if self.next_is("LOWER") {
            let operand = self.parse_operand_argument()?;
            return Ok(self.factory.lower_case(&operand)?);
        }
        if self.next_is("UPPER") {
            let operand = self.parse_operand_argument()?;
            return Ok(self.factory.upper_case(&operand)?);
        }
        Ok(self.parse_property_value()?)
    }

    /// `function '(' [selectorName] ')'`
    fn parse_selector_argument(&mut self) -> Result<String, Thrown> {
        self.scanner.fetch_next_token();
        self.expect(&["("])?;
        let token = self.scanner.fetch_next_token();
        if token == ")" {
            return self.implicit_selector();
        }
        self.expect(&[")"])?;
        Ok(token)
    }

    /// `function '(' DynamicOperand ')'`
    fn parse_operand_argument(&mut self) -> Result<Arc<dyn DynamicOperandInterface>, Thrown> {
        self.scanner.fetch_next_token();
        self.expect(&["("])?;
        let operand = self.parse_dynamic_operand()?;
        self.expect(&[")"])?;
        Ok(operand)
    }

    /// `PropertyValue ::= [selectorName'.'] propertyName`
    fn parse_property_value(&mut self) -> Result<Arc<dyn PropertyValueInterface>, Thrown> {
        let (selector, property) = self.parse_property_of_selector()?;
        self.factory.property_value(&selector, &property)
    }

    /// `CastLiteral ::= 'CAST(' UncastLiteral ' AS ' PropertyType ')'`, after
    /// `CAST`.
    fn parse_cast_literal(&mut self) -> Result<Value, Thrown> {
        self.expect(&["("])?;
        let mut token = self.scanner.fetch_next_token();
        if let Some(quote) = quote_of(&token) {
            token = without_ends(&token).replace(&format!("\\{quote}"), quote);
        }
        self.expect(&["AS"])?;
        let r#type = self.scanner.fetch_next_token();
        let type_value = PropertyType::value_from_name(&r#type).map_err(|_| {
            InvalidQueryException::thrown(format!(
                "Syntax error: attempting to cast to an invalid type '{type}'"
            ))
        })?;
        self.expect(&[")"])?;
        self.value_converter
            .convert_type(
                &Value::from(token.as_str()),
                type_value,
                PropertyType::STRING,
            )
            .map_err(|error| {
                if is_a(&error.class, "Exception") {
                    InvalidQueryException::thrown(format!(
                        "Syntax error: attempting to cast string '{token}' to type '{type}'"
                    ))
                } else {
                    error
                }
            })
    }

    /// `Literal ::= CastLiteral | UncastLiteral`
    ///
    /// A string with the form of a date is a date.
    ///
    /// # Errors
    ///
    /// `InvalidQueryException` for a token that is no literal.
    pub fn parse_literal_value(&mut self) -> Result<Value, Thrown> {
        let token = self.scanner.fetch_next_token();
        if token.eq_ignore_ascii_case("CAST") {
            return self.parse_cast_literal();
        }
        if let Some(quote) = quote_of(&token) {
            let text = without_ends(&token)
                .replace(&format!("\\{quote}"), quote)
                .replace("''", "'");
            return dates::parse_literal(&text).unwrap_or_else(|| Ok(Value::from(text)));
        }
        Ok(match token.as_str() {
            number if is_numeric(number.as_bytes()) => {
                let value = Value::from(number);
                if number.contains('.') {
                    Value::Float(to_float(&value))
                } else {
                    Value::Int(to_int(&value))
                }
            }
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            _ => Value::from(token),
        })
    }

    /// `orderings ::= Ordering {',' Ordering}`
    fn parse_orderings(&mut self) -> Result<Vec<Arc<dyn OrderingInterface>>, Thrown> {
        let mut orderings = vec![self.parse_ordering()?];
        while self.next_is(",") {
            self.expect(&[","])?;
            orderings.push(self.parse_ordering()?);
        }
        Ok(orderings)
    }

    /// `Ordering ::= DynamicOperand ['ASC' | 'DESC']`
    fn parse_ordering(&mut self) -> Result<Arc<dyn OrderingInterface>, Thrown> {
        let operand = self.parse_dynamic_operand()?;
        if self.next_is("DESC") {
            self.expect(&["DESC"])?;
            return self.factory.descending(&operand);
        }
        if self.next_is("ASC") {
            self.expect(&["ASC"])?;
        } else if !matches!(self.next(), "" | ",") {
            return Err(self.syntax_error("invalid ordering"));
        }
        self.factory.ascending(&operand)
    }

    /// `columns ::= (Column {',' Column}) | '*'`; empty for `*`.
    fn scan_columns(&mut self) -> Vec<ColumnData> {
        if self.next() == "*" {
            self.scanner.fetch_next_token();
            return Vec::new();
        }
        let mut columns = vec![self.scan_column()];
        while self.next() == "," {
            self.scanner.fetch_next_token();
            columns.push(self.scan_column());
        }
        columns
    }

    /// The names of a column. The selector can be of a source that comes
    /// later, and so it is examined later.
    pub fn scan_column(&mut self) -> ColumnData {
        let (selector, property) = self.parse_identifier();
        let column = if self.next_is("AS") {
            self.scanner.fetch_next_token();
            self.scanner.fetch_next_token()
        } else {
            property.clone()
        };
        (selector, property, column)
    }

    fn build_column(
        &self,
        (selector, property, column): ColumnData,
    ) -> Result<Arc<dyn ColumnInterface>, Thrown> {
        let selector = self.ensure_selector_name(selector)?;
        self.factory
            .column(&selector, Some(&property), Some(&column))
    }

    /// `[selectorName'.'] name`
    fn parse_identifier(&mut self) -> (Option<String>, String) {
        let token = self.fetch_without_brackets();
        if self.next() == "." {
            self.scanner.fetch_next_token();
            (Some(token), self.fetch_without_brackets())
        } else {
            (None, token)
        }
    }

    /// A property, with the selector that it names or the implicit one.
    fn parse_property_of_selector(&mut self) -> Result<(String, String), Thrown> {
        let (selector, property) = self.parse_identifier();
        Ok((self.ensure_selector_name(selector)?, property))
    }

    fn ensure_selector_name(&self, name: Option<String>) -> Result<String, Thrown> {
        match name {
            Some(name) if self.selectors.contains(&name) => Ok(name),
            Some(name) => Err(InvalidQueryException::thrown(format!(
                "Unknown selector {name} in '{}'",
                self.sql2
            ))),
            None if self.selectors.len() > 1 => Err(InvalidQueryException::thrown(
                "Need an explicit selector name in join queries",
            )),
            None => self.implicit_selector(),
        }
    }

    /// The name of the only selector. Upstream gives the factory an array or
    /// null when there is not exactly one.
    fn implicit_selector(&self) -> Result<String, Thrown> {
        match self.selectors.as_slice() {
            [name] => Ok(name.clone()),
            selectors => Err(Thrown::new(
                "TypeError",
                format!(
                    "The selector name must be of type string, {} given",
                    if selectors.is_empty() {
                        "null"
                    } else {
                        "array"
                    }
                ),
                0,
            )),
        }
    }

    fn fetch_without_brackets(&mut self) -> String {
        without_brackets(self.scanner.fetch_next_token())
    }

    fn next(&self) -> &str {
        self.scanner.lookup_next_token(0)
    }

    fn next_is(&self, value: &str) -> bool {
        self.is_at(0, value)
    }

    fn is_at(&self, offset: usize, value: &str) -> bool {
        self.scanner
            .lookup_next_token(offset)
            .eq_ignore_ascii_case(value)
    }

    fn expect(&mut self, tokens: &[&str]) -> Result<(), Thrown> {
        self.scanner.expect_tokens(tokens, true)
    }

    fn syntax_error(&self, message: &str) -> Thrown {
        InvalidQueryException::thrown(format!("Syntax error: {message} in '{}'", self.sql2))
    }
}

const OR: u8 = 1;
const AND: u8 = 2;

const fn quote_of(token: &str) -> Option<&'static str> {
    match token.as_bytes().first() {
        Some(b'"') => Some("\""),
        Some(b'\'') => Some("'"),
        _ => None,
    }
}

/// `substr($text, 1, -1)`, for a text that starts with a quote or a bracket.
fn without_ends(text: &str) -> &str {
    let mut characters = text.chars();
    characters.next();
    characters.next_back();
    characters.as_str()
}

fn without_brackets(token: String) -> String {
    if token.starts_with('[') && token.ends_with(']') {
        without_ends(&token).to_owned()
    } else {
        token
    }
}

fn string_of(value: &Value, argument: &str) -> Result<String, Thrown> {
    value
        .as_string()
        .map(|text| text.to_string_lossy().into_owned())
        .ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!(
                    "{argument} must be of type string, {} given",
                    value.value_name()
                ),
                0,
            )
        })
}
