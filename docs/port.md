# PHPCR Utils

A port of `phpcr/phpcr-utils` 2.0.3 (`7da1c501`): helpers for code that uses
the PHP Content Repository, the parser and the writer for CND files, the
converters between SQL2 and the query object model, and the commands for
`symfony/console`. MIT; PHPCR Utils source and tests copyright Liip and
others. Unofficial, not affiliated with or endorsed by the PHPCR project.

```rust
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::PropertyType;
use php2rs_phpcr_phpcr_utils::{PathHelper, ValueConverter};

fn example() -> Result<(), Thrown> {
    assert_eq!(PathHelper::get_parent_path("/cms/news")?, "/cms");
    assert_eq!(
        PathHelper::normalize_path("/cms/../news", false, true)?.as_deref(),
        Some("/news")
    );
    let number = ValueConverter.convert_type(
        &Value::from("42"),
        PropertyType::LONG,
        PropertyType::UNDEFINED,
    )?;
    assert_eq!(number, Value::Int(42));
    Ok(())
}
example().unwrap();
```

| Contract | Source | Evidence |
|---|---|---|
| `PathHelper`, `NodeHelper`, `UUIDHelper` | `src/PHPCR/Util/` | their tests; recorded vectors |
| `ValueConverter`: all conversions between the property types | `ValueConverter.php` | `ValueConverterTest`; 8,232 recorded conversions |
| `TreeWalker` with visitors and filters | `TreeWalker.php` | the recorded dumps of a tree |
| `TraversingItemVisitor`: the abstract methods are the trait `TraversingItemVisitorHooks` | `TraversingItemVisitor.php` | recorded visits (upstream's test is a "to do") |
| `cnd`: the readers, the scanner, the parser and the writer | `CND/` | their tests; recorded tokens, node types and texts |
| `qom`: `QueryBuilder`, the generators for SQL1 and SQL2, the converters in both directions, the scanner. A parser for a statement of its own takes a `Sql2Parser` from `Sql2ToQomQueryConverter::parser()`; in PHP, it extends the converter | `QOM/` | their tests; recorded queries |
| `console` (feature `console`): the 14 commands, the two helpers, the tree dumpers, and `application()`, which is `bin/phpcr` | `Console/`, `bin/phpcr` | their tests; the recorded names, texts, arguments and options; recorded dumps |

What PHP does in another way:

- PHP looks whether a visitor of a `TreeWalker` has `setLevel()` and
  `setShowFullPath()`. Here they are methods of `TreeWalkerVisitor` that do
  nothing by default.
- Mocks and subclasses of the console helpers are `PhpcrHelperOverrides`
  and `PhpcrConsoleDumperHelperOverrides`.
- `bin/phpcr` loads `cli-config.php`, which makes the helper set. A Rust
  program makes the helper set and gives it to `application()`.
- The option `--apply-closure` takes PHP code, which `eval()` runs. Here the
  text is the name of a closure that the program gave to the helper with
  `PhpcrHelper::with_closure()`; another text is a `RuntimeException`.

Kept as upstream has it:

- The breadth-first mode of `TraversingItemVisitor` never fills its queues.
- The CND parser refuses the property types `*` and `?`, and gives a
  `TypeError` for `queryops` and for `(?)` as the type of a child node.
- `phpcr:nodes:update` asks for `Y`, `N` or `L`, but the question gives only
  true or false, so no answer is accepted. Use `--no-interaction`.

Not reproduced, and so not claimed:

- PHP runs without end on a quoted text in a CND file that does not end, and
  on a `[` without a `]` in a query (but not as the first character).
  Here they are a `ScannerException` and an `InvalidQueryException`.
- `phpcr:nodes:update` without a terminal and without `--no-interaction`
  asks until PHP has no more memory. Here it is a `RuntimeException`.
- `phpcr:node:dump --ref-format=path` writes the path of a property with one
  reference. PHP makes an array from the node object and fails.
- Dates are those that `php_date` reads. Another text (`12.5`, `a/b`) is an
  exception of the class `Unsupported`.
- The text of an exception names the interface where PHP names the class of
  the implementation.
- The warnings of PHP, for example for `--set-prop` without `=`.
