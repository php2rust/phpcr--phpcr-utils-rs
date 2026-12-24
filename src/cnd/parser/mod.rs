//! Makes node types from a CND text.
//!
//! Upstream: none

mod abstract_parser;
mod cnd_parser;

pub use abstract_parser::AbstractParser;
pub use cnd_parser::{CndDefinitions, CndParser};
