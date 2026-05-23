use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseErrorKind {
    UnterminatedQuote,
    QuoteInUnquotedField,
    CharactersAfterClosingQuote,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub column: usize,
    pub kind: ParseErrorKind,
}

impl ParseError {
    fn new(line: usize, column: usize, kind: ParseErrorKind) -> Self {
        Self { line, column, kind }
    }
}

impl fmt::Display for ParseErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnterminatedQuote => f.write_str("unterminated quoted field"),
            Self::QuoteInUnquotedField => f.write_str("quote inside unquoted field"),
            Self::CharactersAfterClosingQuote => f.write_str("characters after closing quote"),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {} column {}: {}", self.line, self.column, self.kind)
    }
}

impl std::error::Error for ParseError {}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    column: usize,
    delim: char,
}

impl Parser {
    fn new(input: &str, delim: char) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
            line: 1,
            column: 1,
            delim,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn consume_newline(&mut self) {
        if self.peek() == Some('\r') {
            self.advance();
            if self.peek() == Some('\n') {
                self.advance();
            }
        } else if self.peek() == Some('\n') {
            self.advance();
        }
    }

    fn err(&self, kind: ParseErrorKind) -> ParseError {
        ParseError::new(self.line, self.column, kind)
    }

    fn parse_all(&mut self) -> Result<Vec<Vec<String>>, ParseError> {
        let mut records = Vec::new();
        while self.peek().is_some() {
            if matches!(self.peek(), Some('\n') | Some('\r')) {
                self.consume_newline();
                continue;
            }
            records.push(self.parse_record()?);
            if matches!(self.peek(), Some('\n') | Some('\r')) {
                self.consume_newline();
            }
        }
        Ok(records)
    }

    fn parse_record(&mut self) -> Result<Vec<String>, ParseError> {
        let mut fields = Vec::new();
        loop {
            fields.push(self.parse_field()?);
            match self.peek() {
                Some(ch) if ch == self.delim => {
                    self.advance();
                }
                Some('\n') | Some('\r') | None => break,
                Some(_) => return Err(self.err(ParseErrorKind::CharactersAfterClosingQuote)),
            }
        }
        Ok(fields)
    }

    fn parse_field(&mut self) -> Result<String, ParseError> {
        if self.peek() == Some('"') {
            self.parse_quoted_field()
        } else {
            self.parse_plain_field()
        }
    }

    fn parse_plain_field(&mut self) -> Result<String, ParseError> {
        let mut value = String::new();
        while let Some(ch) = self.peek() {
            if ch == self.delim || ch == '\n' || ch == '\r' {
                break;
            }
            if ch == '"' {
                return Err(self.err(ParseErrorKind::QuoteInUnquotedField));
            }
            value.push(ch);
            self.advance();
        }
        Ok(value)
    }

    fn parse_quoted_field(&mut self) -> Result<String, ParseError> {
        self.advance();
        let mut value = String::new();
        loop {
            match self.peek() {
                None => return Err(self.err(ParseErrorKind::UnterminatedQuote)),
                Some('"') => {
                    self.advance();
                    if self.peek() == Some('"') {
                        self.advance();
                        value.push('"');
                    } else {
                        return Ok(value);
                    }
                }
                Some('\r') => {
                    self.advance();
                    if self.peek() == Some('\n') {
                        self.advance();
                    }
                    value.push('\n');
                }
                Some(ch) => {
                    self.advance();
                    value.push(ch);
                }
            }
        }
    }
}

pub fn parse_records(input: &str, delim: char) -> Result<Vec<Vec<String>>, ParseError> {
    Parser::new(input, delim).parse_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(input: &str) -> Vec<Vec<String>> {
        parse_records(input, ',').expect("input should parse")
    }

    #[test]
    fn splits_plain_records() {
        assert_eq!(rows("a,b\nc,d\n"), vec![vec!["a", "b"], vec!["c", "d"]]);
    }

    #[test]
    fn keeps_empty_fields() {
        assert_eq!(rows("a,,c\n,,\n"), vec![vec!["a", "", "c"], vec!["", "", ""]]);
    }

    #[test]
    fn handles_quoted_delimiters() {
        assert_eq!(rows("\"a,b\",c\n"), vec![vec!["a,b", "c"]]);
    }

    #[test]
    fn handles_doubled_quotes() {
        assert_eq!(rows("\"say \"\"hi\"\"\",x\n"), vec![vec!["say \"hi\"", "x"]]);
    }

    #[test]
    fn handles_newlines_inside_quotes() {
        assert_eq!(rows("\"a\nb\",c\n"), vec![vec!["a\nb", "c"]]);
    }

    #[test]
    fn handles_crlf_records() {
        assert_eq!(rows("a,b\r\nc,d\r\n"), vec![vec!["a", "b"], vec!["c", "d"]]);
    }

    #[test]
    fn supports_custom_delimiter() {
        let parsed = parse_records("a|b\n", '|').expect("input should parse");
        assert_eq!(parsed, vec![vec!["a", "b"]]);
    }

    #[test]
    fn rejects_unterminated_quote() {
        let err = parse_records("\"a,b\n", ',').expect_err("quote should fail");
        assert_eq!(err.kind, ParseErrorKind::UnterminatedQuote);
    }

    #[test]
    fn rejects_quote_inside_plain_field() {
        let err = parse_records("a\"b,c\n", ',').expect_err("quote should fail");
        assert_eq!(err.kind, ParseErrorKind::QuoteInUnquotedField);
    }

    #[test]
    fn rejects_text_after_closing_quote() {
        let err = parse_records("\"a\"x,b\n", ',').expect_err("text should fail");
        assert_eq!(err.kind, ParseErrorKind::CharactersAfterClosingQuote);
    }
}
