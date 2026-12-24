//! Port of tests/PHPCR/Tests/Util/CND/Reader/BufferReaderTest.php.
//!
//! Upstream: phpcr/phpcr-utils tests/PHPCR/Tests/Util/CND/Reader/BufferReaderTest.php

use php2rs_phpcr_phpcr_utils::cnd::reader::{BufferReader, ReaderInterface};

/// `forward()` until the reader has `text`, one character at a time.
#[track_caller]
fn forward(reader: &mut BufferReader, text: &str) {
    for end in 1..=text.len() {
        assert_eq!(reader.forward(), &text.as_bytes()[..end]);
    }
}

#[test]
fn testConstruct() {
    let buffer = "Some random\nor\r\nstring";
    let mut reader = BufferReader::new(buffer);
    let eof = [reader.get_eof_marker()];

    let mut expected = buffer.replace("\r\n", "\n").into_bytes();
    expected.extend(eof);
    assert_eq!(reader.buffer(), expected);
    assert_eq!(reader.start_pos(), 0);
    assert_eq!(reader.forward_pos(), 0);

    assert_eq!(reader.get_current_line(), 1);
    assert_eq!(reader.get_current_column(), 1);

    assert_eq!(reader.current(), b"");
    forward(&mut reader, "So");

    reader.rewind();

    assert_eq!(reader.get_current_line(), 1);
    assert_eq!(reader.get_current_column(), 1);

    assert_eq!(reader.current(), b"");
    forward(&mut reader, "Some");
    assert_eq!(reader.consume(), b"Some");

    assert_eq!(reader.get_current_column(), 5);

    forward(&mut reader, " r");
    reader.rewind();
    forward(&mut reader, " ");
    assert_eq!(reader.consume(), b" ");

    assert_eq!(reader.get_current_column(), 6);

    forward(&mut reader, "random");
    assert_eq!(reader.consume(), b"random");

    assert_eq!(reader.get_current_column(), 12);

    forward(&mut reader, "\n");
    assert_eq!(reader.consume(), b"\n");

    assert_eq!(reader.get_current_line(), 2);
    assert_eq!(reader.get_current_column(), 1);
    forward(&mut reader, "or");
    assert_eq!(reader.consume(), b"or");
    forward(&mut reader, "\n");
    assert_eq!(reader.consume(), b"\n");

    assert_eq!(reader.get_current_line(), 3);
    assert_eq!(reader.get_current_column(), 1);

    forward(&mut reader, "string");
    assert_eq!(reader.consume(), b"string");

    assert_eq!(reader.get_current_line(), 3);
    assert_eq!(reader.get_current_column(), 7);

    assert_eq!(reader.forward(), eof);
    assert_eq!(reader.consume(), eof);
    assert_eq!(reader.forward(), eof);
}

#[test]
fn testConstructEmptyString() {
    let mut reader = BufferReader::new("");
    let eof = [reader.get_eof_marker()];

    assert_eq!(reader.buffer(), eof);
    assert_eq!(reader.start_pos(), 0);
    assert_eq!(reader.forward_pos(), 0);

    assert_eq!(reader.get_current_line(), 1);
    assert_eq!(reader.get_current_column(), 1);

    assert_eq!(reader.current(), b"");
    assert_eq!(reader.forward(), eof);
    assert_eq!(reader.forward(), eof);
    reader.rewind();
    assert_eq!(reader.forward(), eof);
    assert_eq!(reader.consume(), eof);
}
