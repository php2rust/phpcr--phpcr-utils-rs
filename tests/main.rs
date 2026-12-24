//! The integration tests, built as one binary: one link instead of one per
//! file. Each `tests/*.rs` file is a module.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "test code; a panic is a test failure"
)]
#![allow(non_snake_case, reason = "the test names of upstream")]

#[cfg(feature = "console")]
mod console_support;
mod qom_support;
mod support;
mod template_support;
mod tree_support;
mod vectors;

mod cnd_buffer_reader_test;
mod cnd_file_reader_test;
mod cnd_generic_scanner_test;
mod cnd_token_queue_test;
mod cnd_token_test;
#[cfg(feature = "console")]
mod console_node_dump_command_test;
#[cfg(feature = "console")]
mod console_node_move_command_test;
#[cfg(feature = "console")]
mod console_node_remove_command_test;
#[cfg(feature = "console")]
mod console_node_touch_command_test;
#[cfg(feature = "console")]
mod console_node_type_list_command_test;
#[cfg(feature = "console")]
mod console_node_type_register_command_test;
#[cfg(feature = "console")]
mod console_nodes_update_command_test;
#[cfg(feature = "console")]
mod console_phpcr_console_dumper_helper_test;
#[cfg(feature = "console")]
mod console_vectors;
#[cfg(feature = "console")]
mod console_workspace_create_command_test;
#[cfg(feature = "console")]
mod console_workspace_delete_command_test;
#[cfg(feature = "console")]
mod console_workspace_export_command_test;
#[cfg(feature = "console")]
mod console_workspace_import_command_test;
#[cfg(feature = "console")]
mod console_workspace_list_command_test;
#[cfg(feature = "console")]
mod console_workspace_purge_command_test;
#[cfg(feature = "console")]
mod console_workspace_query_command_test;
mod node_helper_test;
mod path_helper_test;
mod qom_query_builder_test;
mod qom_sql1_generator_test;
mod qom_sql2_generator_test;
mod qom_sql2_scanner_test;
mod qom_sql2_to_qom_query_converter_test;
mod uuid_helper_test;
mod value_converter_test;
