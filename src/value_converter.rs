//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/ValueConverter.php

use std::cmp::Ordering;

use php2rs_compatibility_tools::value::bcmath::BcNumber;
use php2rs_compatibility_tools::value::numeric::float_to_int;
use php2rs_compatibility_tools::value::ops::{to_float, to_int, to_string};
use php2rs_compatibility_tools::value::stream::{
    Resource, fopen, fwrite, rewind, stream_get_contents, temp_stream,
};
use php2rs_compatibility_tools::value::url::rawurlencode;
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};
use php2rs_phpcr_phpcr::php::var_export;
use php2rs_phpcr_phpcr::{
    ExceptionClass, PropertyType, RepositoryException, ValueFormatException, node_of, property_of,
};

use crate::dates;

/// Conversion of values between the property types of PHPCR.
#[derive(Debug, Clone, Default)]
pub struct ValueConverter;

#[expect(
    clippy::unused_self,
    reason = "methods in PHP, that a subclass can change"
)]
impl ValueConverter {
    /// The property type of a value.
    ///
    /// As [`PropertyType::determine_type`]; for an array, the type of its
    /// first element, and `STRING` for an empty array.
    ///
    /// # Errors
    ///
    /// `ValueFormatException` when the value has no property type.
    pub fn determine_type(&self, value: &Value, weak: bool) -> Result<i64, Thrown> {
        match value {
            Value::Array(array) => match array.first() {
                Some((_, first)) => PropertyType::determine_type(first, weak),
                // There is no value to look at; Jackrabbit also takes string.
                None => Ok(PropertyType::STRING),
            },
            value => PropertyType::determine_type(value, weak),
        }
    }

    /// Convert `value` to the format of `type`, by the table in the JCR
    /// specification (3.6.4).
    ///
    /// Each element of an array is converted. With `src_type` (not
    /// [`PropertyType::UNDEFINED`]), the conversion also examines whether the
    /// specification permits it: a name, a path, a URI and a decimal are
    /// strings, and only `src_type` can tell them from other strings.
    ///
    /// | to | from |
    /// |---|---|
    /// | `STRING` | all types: a date in the JCR form, a node as its identifier |
    /// | `BINARY` | all types, through a string |
    /// | `LONG`, `DOUBLE` | string, numbers, boolean, decimal, date (Unix time) |
    /// | `DATE` | string, numbers and decimal (Unix time) |
    /// | `BOOLEAN` | string (all but `''` and `'0'` are true), numbers, date, decimal |
    /// | `NAME`, `PATH` | string, name, path, URI |
    /// | `REFERENCE`, `WEAKREFERENCE` | string, references |
    /// | `URI` | string, name, path (both URL encoded) |
    /// | `DECIMAL` | string, numbers, boolean, date (Unix time) |
    ///
    /// A stream is read to a string first, except when `type` is `BINARY`.
    ///
    /// # Errors
    ///
    /// `ValueFormatException` when the value cannot be converted,
    /// `RepositoryException` when the value does not agree with `src_type`.
    pub fn convert_type(&self, value: &Value, r#type: i64, src_type: i64) -> Result<Value, Thrown> {
        if let Value::Array(array) = value {
            let converted: Vec<Value> = array
                .values()
                .map(|value| self.convert_type(value, r#type, src_type))
                .collect::<Result<_, _>>()?;
            return Ok(Value::Array(PhpArray::list(converted)));
        }

        let mut src_type = if src_type == PropertyType::UNDEFINED {
            self.determine_type(value, false)?
        } else {
            src_type
        };
        let mut value = match property_of(value) {
            Some(property) => property.get_value()?,
            None => value.clone(),
        };

        if src_type == PropertyType::BINARY
            && r#type != PropertyType::BINARY
            && let Value::Resource(stream) = &value
        {
            let text = stream_get_contents(stream, None, -1)?;
            rewind(stream)?;
            value = text.map_or(Value::Bool(false), Value::String);
            src_type = PropertyType::STRING;
        } else if is_reference(src_type)
            && let Some(node) = node_of(&value)
        {
            if !node.is_node_type("mix:referenceable")? {
                return Err(ValueFormatException::thrown(format!(
                    "Node {} is not referenceable",
                    node.get_path()?
                )));
            }
            value = Value::from(node.get_identifier()?);
        }

        match r#type {
            PropertyType::STRING => to_string_type(value, src_type),
            PropertyType::BINARY => self.to_binary(value, src_type),
            PropertyType::LONG => match src_type {
                _ if is_number_like(src_type) => Ok(Value::Int(to_int(&value))),
                PropertyType::DATE => timestamp(&value).map(Value::Int),
                _ => Err(refused(&value, "a LONG", "a LONG")),
            },
            PropertyType::DOUBLE => match src_type {
                _ if is_number_like(src_type) => Ok(Value::Float(to_float(&value))),
                PropertyType::DATE => {
                    timestamp(&value).map(|time| Value::Float(to_float(&Value::Int(time))))
                }
                _ => Err(refused(&value, "a DOUBLE", "a DOUBLE")),
            },
            PropertyType::DATE => to_date(value, src_type),
            PropertyType::BOOLEAN => match src_type {
                PropertyType::STRING
                | PropertyType::LONG
                | PropertyType::DOUBLE
                | PropertyType::BOOLEAN => Ok(Value::Bool(value.is_truthy())),
                PropertyType::DATE => Ok(Value::Bool(get_timestamp(&value)? != 0)),
                // "0.0" is false too.
                PropertyType::DECIMAL => {
                    Ok(Value::Bool(Value::Float(to_float(&value)).is_truthy()))
                }
                _ => Err(refused(&value, "a BOOLEAN", "a BOOLEAN")),
            },
            PropertyType::NAME => match src_type {
                PropertyType::STRING
                | PropertyType::PATH
                | PropertyType::NAME
                | PropertyType::URI => Ok(value),
                _ => Err(refused(&value, "a NAME", "NAME")),
            },
            PropertyType::PATH => match src_type {
                PropertyType::STRING
                | PropertyType::NAME
                | PropertyType::PATH
                | PropertyType::URI => Ok(value),
                _ => Err(refused(&value, "a PATH", "PATH")),
            },
            PropertyType::REFERENCE | PropertyType::WEAKREFERENCE => match src_type {
                PropertyType::STRING | PropertyType::REFERENCE | PropertyType::WEAKREFERENCE => {
                    if value.is_truthy() {
                        Ok(value)
                    } else {
                        Err(with_export("Value", &value, "is not a valid unique id"))
                    }
                }
                _ => Err(refused(&value, "a unique id", "unique id")),
            },
            PropertyType::URI => to_uri(value, src_type),
            PropertyType::DECIMAL => match src_type {
                PropertyType::STRING => Ok(value),
                PropertyType::LONG
                | PropertyType::DOUBLE
                | PropertyType::BOOLEAN
                | PropertyType::DECIMAL => to_string(&value).map(Value::String),
                PropertyType::DATE => Ok(Value::from(get_timestamp(&value)?.to_string())),
                _ => Err(refused(&value, "a DECIMAL", "a DECIMAL")),
            },
            _ => Err(ValueFormatException::thrown(format!(
                "Unexpected target type '{type}' in conversion"
            ))),
        }
    }

    fn to_binary(&self, value: Value, src_type: i64) -> Result<Value, Thrown> {
        if matches!(value, Value::Resource(_)) {
            return Ok(value);
        }
        let value = if matches!(value, Value::String(_)) {
            value
        } else {
            self.convert_type(&value, PropertyType::STRING, src_type)?
        };
        memory_stream(string_argument(&value, "fwrite", 2, "data")?).map(Value::Resource)
    }
}

const fn is_reference(property_type: i64) -> bool {
    matches!(
        property_type,
        PropertyType::REFERENCE | PropertyType::WEAKREFERENCE
    )
}

const fn is_number_like(property_type: i64) -> bool {
    matches!(
        property_type,
        PropertyType::STRING
            | PropertyType::LONG
            | PropertyType::DOUBLE
            | PropertyType::BOOLEAN
            | PropertyType::DECIMAL
    )
}

fn to_string_type(value: Value, src_type: i64) -> Result<Value, Thrown> {
    match src_type {
        PropertyType::DATE => dates::date_time(&value)
            .map(|date| Value::from(dates::jcr_text(&date)))
            .ok_or_else(|| {
                RepositoryException::thrown(
                    "Cannot convert a date that is not a \\DateTime instance to string",
                )
            }),
        PropertyType::NAME | PropertyType::PATH => Ok(value),
        _ => match &value {
            Value::Object(object) => Err(ValueFormatException::thrown(format!(
                "Cannot convert object of class \"{}\" to STRING",
                object.class()
            ))),
            Value::Resource(stream) if stream.is_open() => Err(ValueFormatException::thrown(
                "Inconsistency: Non-binary property should not have resource stream value",
            )),
            value => to_string(value).map(Value::String),
        },
    }
}

fn to_date(value: Value, src_type: i64) -> Result<Value, Thrown> {
    match src_type {
        PropertyType::STRING | PropertyType::DATE => {
            if dates::date_time(&value).is_some() {
                return Ok(value);
            }
            let text = string_argument(&value, "DateTime::__construct", 1, "datetime")?;
            dates::parse(&text.to_string_lossy()).map_err(|error| {
                if error.class == "Unsupported" {
                    return error;
                }
                let mut message = b"String '".to_vec();
                message.extend(text.as_bytes());
                message.extend(b"' is not a valid date");
                ValueFormatException::thrown_from(message, 0, Some(error))
            })
        }
        PropertyType::LONG => match value {
            Value::Int(timestamp) => Ok(dates::from_timestamp(timestamp)),
            value => Err(type_error(
                "DateTime::setTimestamp",
                1,
                "timestamp",
                "int",
                &value,
            )),
        },
        PropertyType::DOUBLE => match value {
            Value::Int(_) | Value::Float(_) => Ok(date_of_number(to_float(&value))),
            value => Err(type_error("round", 1, "num", "int|float", &value)),
        },
        PropertyType::DECIMAL => {
            let text = string_argument(&value, "bccomp", 1, "num1")?;
            if is_too_large(text.as_bytes())? {
                return Err(ValueFormatException::thrown(
                    "Decimal number is too large for integer",
                ));
            }
            Ok(date_of_number(to_float(&value)))
        }
        _ => Err(refused(&value, "a DATE", "DATE")),
    }
}

fn to_uri(value: Value, src_type: i64) -> Result<Value, Thrown> {
    match src_type {
        PropertyType::STRING | PropertyType::URI => Ok(value),
        PropertyType::NAME => {
            let name = string_argument(&value, "rawurlencode", 1, "string")?;
            let mut uri = b"../".to_vec();
            uri.extend(rawurlencode(name.as_bytes()));
            Ok(Value::string(uri))
        }
        // PHP makes a string of these values when it adds `./`.
        PropertyType::PATH
            if matches!(
                value,
                Value::Null | Value::Bool(_) | Value::Int(_) | Value::Float(_)
            ) =>
        {
            let mut uri = b"./".to_vec();
            uri.extend(rawurlencode(to_string(&value)?.as_bytes()));
            Ok(Value::string(uri))
        }
        PropertyType::PATH => {
            let path = string_argument(&value, "rawurlencode", 1, "string")?.as_bytes();
            let mut uri = match path.first() {
                None | Some(b'/' | b'.') => Vec::new(),
                Some(_) => b"./".to_vec(),
            };
            for (position, segment) in path.split(|&byte| byte == b'/').enumerate() {
                if position > 0 {
                    uri.push(b'/');
                }
                uri.extend(rawurlencode(segment));
            }
            Ok(Value::string(uri))
        }
        _ => Err(refused(&value, "a URI", "URI")),
    }
}

/// `(new \DateTime())->setTimestamp((int) round($number))`.
fn date_of_number(number: f64) -> Value {
    dates::from_timestamp(float_to_int(number.round()))
}

/// `1 === bccomp($text, (string) PHP_INT_MAX)`: without the fraction.
fn is_too_large(text: &[u8]) -> Result<bool, Thrown> {
    let ill_formed = || {
        Thrown::new(
            "ValueError",
            "bccomp(): Argument #1 ($num1) is not well-formed",
            0,
        )
    };
    BcNumber::parse(text).ok_or_else(ill_formed)?;
    let integer = text.split(|&byte| byte == b'.').next().unwrap_or(text);
    let integer = BcNumber::parse(integer).ok_or_else(ill_formed)?;
    let maximum = BcNumber::parse(i64::MAX.to_string().as_bytes()).ok_or_else(ill_formed)?;
    Ok(integer.compare(&maximum) == Ordering::Greater)
}

/// The Unix time of a `\DateTime`.
fn timestamp(value: &Value) -> Result<i64, Thrown> {
    dates::date_time(value)
        .map(|date| date.timestamp())
        .ok_or_else(|| RepositoryException::thrown("something weird"))
}

/// `$value->getTimestamp()`.
fn get_timestamp(value: &Value) -> Result<i64, Thrown> {
    dates::date_time(value)
        .map(|date| date.timestamp())
        .ok_or_else(|| {
            let message = match value {
                Value::Object(object) => {
                    format!(
                        "Call to undefined method {}::getTimestamp()",
                        object.class()
                    )
                }
                value => format!(
                    "Call to a member function getTimestamp() on {}",
                    value.value_name()
                ),
            };
            Thrown::new("Error", message, 0)
        })
}

/// A `php://memory` stream that holds `text`, at the start.
fn memory_stream(text: &PhpString) -> Result<Resource, Thrown> {
    let Ok(Some(stream)) = fopen(b"php://memory", b"rwb+") else {
        return Ok(temp_stream(text.as_bytes()));
    };
    fwrite(&stream, text.as_bytes())?;
    rewind(&stream)?;
    Ok(stream)
}

/// The error for a value that has no conversion: `object_target` is the
/// target in the message for an object, `target` for another value.
fn refused(value: &Value, object_target: &str, target: &str) -> Thrown {
    if let Value::Object(object) = value {
        return ValueFormatException::thrown(format!(
            "Cannot convert object of class \"{}\" to {object_target}",
            object.class()
        ));
    }
    with_export("Cannot convert", value, &format!("to {target}"))
}

fn with_export(start: &str, value: &Value, end: &str) -> Thrown {
    let mut message = format!("{start} \"").into_bytes();
    message.extend(var_export(value));
    message.extend(format!("\" {end}").into_bytes());
    ValueFormatException::thrown(message)
}

fn string_argument<'a>(
    value: &'a Value,
    function: &str,
    position: usize,
    name: &str,
) -> Result<&'a PhpString, Thrown> {
    value
        .as_string()
        .ok_or_else(|| type_error(function, position, name, "string", value))
}

/// The `TypeError` of PHP's strict types.
fn type_error(
    function: &str,
    position: usize,
    name: &str,
    expected: &str,
    given: &Value,
) -> Thrown {
    Thrown::new(
        "TypeError",
        format!(
            "{function}(): Argument #{position} (${name}) must be of type {expected}, {} given",
            given.value_name()
        ),
        0,
    )
}
