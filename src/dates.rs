//! `\DateTime` objects for the converter, the visitors and the queries.
//!
//! The ports have two classes for PHP's `\DateTime`: the one of `php_value`,
//! which Doctrine's ports use, and the one of `php_date`. This package reads
//! both and makes the first.
//!
//! Upstream: none

use php2rs_compatibility_tools::date::object::{DateTime as PhpDateObject, thrown};
use php2rs_compatibility_tools::date::{DateTimeImmutable as PhpDate, DateTimeZone};
use php2rs_compatibility_tools::value::date_create::create_from_format;
use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, TimeZone, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::{Thrown, Value};

/// The date of a `\DateTime` object; `None` for another value, also for a
/// `\DateTimeImmutable`.
pub fn date_time(value: &Value) -> Option<DateTimeImmutable> {
    let object = value.as_object()?;
    object
        .downcast_ref::<DateTime>()
        .map(DateTime::get)
        .or_else(|| {
            object
                .downcast_ref::<PhpDateObject>()
                .map(|date| convert(&date.get()))
        })
}

/// `new \DateTime($text)`.
///
/// # Errors
///
/// The exception of PHP; class `Unsupported` for a text that `php_date`
/// does not read.
pub fn parse(text: &str) -> Result<Value, Thrown> {
    let zone = DateTimeZone::new(&date_default_timezone_get().name()).ok();
    PhpDate::new(text, zone.as_ref())
        .map(|date| DateTime::object(convert(&date)))
        .map_err(|error| thrown(&error))
}

/// `(new \DateTime())->setTimestamp($timestamp)`.
pub fn from_timestamp(timestamp: i64) -> Value {
    DateTime::object(DateTimeImmutable::from_timestamp(
        timestamp,
        0,
        date_default_timezone_get(),
    ))
}

/// The form of dates in JCR: `Y-m-d\TH:i:s.` with milliseconds (cut, not
/// rounded) and the offset.
pub fn jcr_text(date: &DateTimeImmutable) -> String {
    format!(
        "{}.{:03}{}",
        date.format("Y-m-d\\TH:i:s"),
        date.microsecond() / 1000,
        date.format("P")
    )
}

fn convert(date: &PhpDate) -> DateTimeImmutable {
    let zone = date.get_timezone();
    let name = zone.get_name();
    let offset = TimeZone::Offset(date.get_offset());
    let zone = match (zone.timezone_type(), name.as_str()) {
        (2, "Z") => TimeZone::Zulu,
        (2, "GMT") => TimeZone::Gmt,
        // Another abbreviation (`CEST`) keeps only its offset.
        (1 | 2, name) if name != "UTC" => offset,
        (_, name) => TimeZone::identifier(name).unwrap_or(offset),
    };
    DateTimeImmutable::from_timestamp(date.get_timestamp(), date.get_microsecond(), zone)
}

/// The date of a string in a query: `YYYY-MM-DD`, or that with a time;
/// `None` for another string. PHP gives `false` for a time that it cannot
/// read.
pub fn parse_literal(text: &str) -> Option<Result<Value, Thrown>> {
    let line = text.strip_suffix('\n').unwrap_or(text).as_bytes();
    let has_form = |form: &[u8]| {
        line.len() >= form.len()
            && line.iter().zip(form).all(|(byte, form)| match form {
                b'd' => byte.is_ascii_digit(),
                _ => byte == form,
            })
    };
    let text = if line.len() == 10 && has_form(b"dddd-dd-dd") {
        format!("{text} 00:00:00")
    } else if has_form(b"dddd-dd-dd dd:dd:d") && line[18..].iter().all(u8::is_ascii_digit) {
        text.to_owned()
    } else {
        return None;
    };
    Some(
        create_from_format(b"Y-m-d H:i:s", text.as_bytes(), None)
            .map(|date| date.map_or(Value::Bool(false), DateTime::object))
            .map_err(|unsupported| Thrown::new("Unsupported", unsupported.0, 0)),
    )
}
