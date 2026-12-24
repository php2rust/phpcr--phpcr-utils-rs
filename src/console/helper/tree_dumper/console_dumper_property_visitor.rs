//! Upstream: phpcr/phpcr-utils src/PHPCR/Util/Console/Helper/TreeDumper/ConsoleDumperPropertyVisitor.php

use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};
use php2rs_phpcr_phpcr::{
    Item, ItemVisitorInterface, OneOrMany, PropertyInterface, PropertyType, node_of,
};

use super::{ConsoleDumperItemVisitor, SharedOutput};
use crate::TreeWalkerVisitor;
use crate::print_r::print_r;

/// Writes the name and the value of each property.
#[derive(Debug)]
pub struct ConsoleDumperPropertyVisitor<'o> {
    base: ConsoleDumperItemVisitor<'o>,
    max_line_length: i64,
    ref_format: String,
}

impl<'o> ConsoleDumperPropertyVisitor<'o> {
    /// - `max_line_length`: the number of bytes of a value to write
    /// - `ref_format`: `path` writes the paths of the nodes that a reference
    ///   points to, all other texts write the identifiers
    pub fn new(output: SharedOutput<'o>, max_line_length: i64, ref_format: &str) -> Self {
        Self {
            base: ConsoleDumperItemVisitor::new(output),
            max_line_length,
            ref_format: ref_format.to_owned(),
        }
    }

    /// The value as one line, cut at the largest length.
    fn line(&self, value: OneOrMany<PhpString>) -> Vec<u8> {
        let mut value = match value {
            OneOrMany::One(text) => text.as_bytes().to_vec(),
            OneOrMany::Many(texts) => print_r(&Value::Array(PhpArray::list(
                texts.into_iter().map(Value::String),
            ))),
        };
        let length = i64::try_from(value.len()).unwrap_or(i64::MAX);
        if length > self.max_line_length {
            // `substr()`: a negative length counts from the end.
            let end = if self.max_line_length < 0 {
                length.saturating_add(self.max_line_length).max(0)
            } else {
                self.max_line_length
            };
            value.truncate(usize::try_from(end).unwrap_or(0));
            value.extend(b"...");
        }
        value.retain(|byte| !matches!(byte, b'\n' | b'\t'));
        value
    }

    /// The nodes that a reference points to, in the format of the visitor.
    fn references(&self, property: &dyn PropertyInterface) -> Result<Vec<String>, Thrown> {
        if self.ref_format != "path" {
            return Ok(property
                .get_string()?
                .into_vec()
                .iter()
                .map(|text| text.to_string_lossy().into_owned())
                .collect());
        }
        let value = property.get_value()?;
        let nodes: Vec<_> = match &value {
            Value::Array(values) => values.iter().map(|(_, value)| value).collect(),
            value => vec![value],
        };
        nodes
            .into_iter()
            .map(|value| {
                node_of(value).map_or_else(
                    || {
                        Err(Thrown::new(
                            "Error",
                            format!(
                                "Call to a member function getPath() on {}",
                                value.debug_type()
                            ),
                            0,
                        ))
                    },
                    |node| node.get_path(),
                )
            })
            .collect()
    }
}

impl ItemVisitorInterface for ConsoleDumperPropertyVisitor<'_> {
    fn visit(&mut self, item: &Item) -> Result<(), Thrown> {
        let Item::Property(property) = item else {
            return Err(Thrown::new(
                "Exception",
                "Internal error: did not expect to visit a non-property object: PHPCR\\NodeInterface",
                0,
            ));
        };
        let value = self.line(property.get_string()?);
        let references = if matches!(
            property.get_type()?,
            PropertyType::WEAKREFERENCE | PropertyType::REFERENCE
        ) {
            Some(self.references(&**property)?)
        } else {
            None
        };

        let indent = self.base.indent(1);
        self.base.writeln(&format!(
            "{indent}- <info>{}</info> = {}",
            property.get_name()?,
            match &references {
                Some(_) => String::new(),
                None => String::from_utf8_lossy(&value).into_owned(),
            }
        ))?;
        for reference in references.unwrap_or_default() {
            self.base.writeln(&format!(
                "{indent} - <info>{}</info>: {reference}",
                self.ref_format
            ))?;
        }
        Ok(())
    }
}

impl TreeWalkerVisitor for ConsoleDumperPropertyVisitor<'_> {
    fn set_level(&mut self, level: i64) {
        self.base.set_level(level);
    }
}
