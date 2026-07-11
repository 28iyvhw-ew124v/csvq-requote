use csvq::{parse, requote, CsvError, LineEnding};

#[test]
fn quotes_fields_that_hold_separators() {
    let input = "host,note\nns1,\"ttl 300, cached\"\n";
    let out = requote(input, LineEnding::CrLf, false).unwrap();
    assert_eq!(out, "host,note\r\nns1,\"ttl 300, cached\"\r\n");
}

#[test]
fn doubles_embedded_quotes() {
    let out = requote("1,\"say \"\"hi\"\"\"\n", LineEnding::Lf, false).unwrap();
    assert_eq!(out, "1,\"say \"\"hi\"\"\"\n");
}

#[test]
fn keeps_newlines_inside_quoted_fields() {
    let records = parse("a,\"line one\nline two\"\n", false).unwrap();
    assert_eq!(records[0][1], "line one\nline two");
}

#[test]
fn normalizes_crlf_and_cr_separators() {
    let out = requote("a,b\r\nc,d\re,f\n", LineEnding::Lf, false).unwrap();
    assert_eq!(out, "a,b\nc,d\ne,f\n");
}

#[test]
fn strict_mode_rejects_bare_quotes() {
    let err = parse("a,b\"c\n", true).unwrap_err();
    assert_eq!(err, CsvError::QuoteInUnquotedField { line: 1 });
}

#[test]
fn lenient_mode_keeps_bare_quotes_as_data() {
    let records = parse("a,b\"c\n", false).unwrap();
    assert_eq!(records[0][1], "b\"c");
}

#[test]
fn unclosed_quote_reports_starting_line() {
    let err = parse("a,b\nc,\"open\n", true).unwrap_err();
    assert_eq!(err, CsvError::UnclosedQuote { line: 2 });
}

#[test]
fn trailing_empty_field_survives() {
    let out = requote("a,b,\n", LineEnding::CrLf, false).unwrap();
    assert_eq!(out, "a,b,\r\n");
}

#[test]
fn empty_input_stays_empty() {
    assert_eq!(requote("", LineEnding::CrLf, false).unwrap(), "");
}
