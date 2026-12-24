//! Port of tests/PHPCR/Tests/Util/Console/Helper/PhpcrConsoleDumperHelperTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/Console/Helper/PhpcrConsoleDumperHelperTest.php

use php2rs_phpcr_phpcr_utils::console::helper::{DumperOptions, PhpcrConsoleDumperHelper};
use symfony_console::output::null_output::NullOutput;

#[test]
fn testGetTreeWalker() {
    for show_props in [false, true] {
        let mut output = NullOutput::new();
        let options = DumperOptions {
            show_props,
            ..DumperOptions::default()
        };
        let walker = PhpcrConsoleDumperHelper::new().get_tree_walker(&mut output, &options);
        let visitor = walker
            .property_visitor()
            .map(|visitor| format!("{visitor:?}"));
        if show_props {
            // `assertInstanceOf()`: the visitor borrows the output, so it has
            // no `Any`. Its debug text names its class.
            let visitor = visitor.unwrap();
            assert!(
                visitor.starts_with("ConsoleDumperPropertyVisitor"),
                "{visitor}"
            );
        } else {
            assert_eq!(visitor, None);
        }
    }
}
