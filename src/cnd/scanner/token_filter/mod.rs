//! Filters that remove tokens.
//!
//! Upstream: none

mod no_comments_filter;
mod no_newlines_filter;
mod no_whitespaces_filter;
mod token_filter_chain;
mod token_filter_interface;
mod token_type_filter;

pub use no_comments_filter::NoCommentsFilter;
pub use no_newlines_filter::NoNewlinesFilter;
pub use no_whitespaces_filter::NoWhitespacesFilter;
pub use token_filter_chain::TokenFilterChain;
pub use token_filter_interface::TokenFilterInterface;
pub use token_type_filter::TokenTypeFilter;
