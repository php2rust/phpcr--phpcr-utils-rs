//! Port of tests/PHPCR/Tests/Util/CND/Reader/FileReaderTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/CND/Reader/FileReaderTest.php

use php2rs_phpcr_phpcr_utils::cnd::reader::{FileReader, ReaderInterface};

const FILEPATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/cnd/TestFile.txt");

/// `$this->chars`: the characters of the file, with one more end of line, as
/// upstream has it.
const CHARS: &[u8] = b"This is a test file...\n\n...containing dummy content.\n\n";

#[test]
fn testConstructFileNotFound() {
    let thrown = FileReader::new("unexisting_file").unwrap_err();
    assert_eq!(thrown.class, "InvalidArgumentException");
}

#[test]
fn testGetPath() {
    assert_eq!(FileReader::new(FILEPATH).unwrap().get_path(), FILEPATH);
}

#[test]
fn testGetNextChar() {
    let mut reader = FileReader::new(FILEPATH).unwrap();
    let eof = Some(reader.get_eof_marker());
    let mut line = 1;
    let mut column = 1;

    for (i, char) in CHARS.iter().enumerate() {
        let peek = reader.current_char();
        if peek == eof {
            assert_eq!(i, CHARS.len() - 1);
            break;
        }

        assert_eq!(reader.get_current_line(), line);
        assert_eq!(reader.get_current_column(), column);

        // Assert isEof is false before the end of the file
        assert!(!reader.is_eof());

        // Assert isEol is true at end of the lines
        if peek == Some(b'\n') {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }

        // Assert the next character is the expected one
        assert_eq!(peek, Some(*char), "Character mismatch at position {i}");

        reader.forward();
        reader.consume();
    }

    // Check it's the end of the file
    assert_eq!(reader.current_char(), eof);
    assert!(reader.is_eof());
    assert_eq!(reader.forward_char(), None);
}
