use fsplit::{parse_records, ParseErrorKind};

#[test]
fn preserves_leading_and_trailing_spaces() {
    let parsed = parse_records(" a , b \n", ',').expect("input should parse");
    assert_eq!(parsed, vec![vec![" a ", " b "]]);
}

#[test]
fn quoted_field_can_be_empty() {
    let parsed = parse_records("\"\",x\n", ',').expect("input should parse");
    assert_eq!(parsed, vec![vec!["", "x"]]);
}

#[test]
fn reports_line_and_column_for_bad_quote() {
    let err = parse_records("ok\n\"bad", ',').expect_err("quote should fail");
    assert_eq!(err.kind, ParseErrorKind::UnterminatedQuote);
    assert_eq!((err.line, err.column), (2, 5));
}
