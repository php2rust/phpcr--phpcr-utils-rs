//! `print_r()`, for the console commands.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// `print_r($value, true)`.
pub fn print_r(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    write_value(&mut out, value, 0);
    out
}

fn write_value(out: &mut Vec<u8>, value: &Value, level: usize) {
    match value {
        Value::Array(array) => write_entries(out, "Array", array, level),
        Value::Object(object) => write_entries(
            out,
            &format!("{} Object", object.class()),
            &object.properties(),
            level,
        ),
        scalar => {
            if let Some(text) = scalar.to_php_string() {
                out.extend(text.as_bytes());
            }
        }
    }
}

fn write_entries(out: &mut Vec<u8>, head: &str, entries: &PhpArray, level: usize) {
    let indent = " ".repeat(level * 8);
    out.extend(format!("{head}\n{indent}(\n").bytes());
    for (key, value) in entries.iter() {
        out.extend(format!("{indent}    [").bytes());
        match key {
            Key::Int(index) => out.extend(index.to_string().bytes()),
            Key::Str(name) => out.extend(name.as_bytes()),
        }
        out.extend(b"] => ");
        write_value(out, value, level + 1);
        out.push(b'\n');
    }
    out.extend(format!("{indent})\n").bytes());
}
