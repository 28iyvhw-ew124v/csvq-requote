//! RFC 4180 field re-quoting.
//!
//! `parse` walks a document once and returns logical records. `requote` puts
//! those records back together with quoting decided from scratch, so a
//! hand-edited file comes out canonical.

use std::fmt;

/// Problems raised while reading a CSV document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    /// A quoted field reached the end of the document without closing.
    UnclosedQuote { line: usize },
    /// A bare quote appeared inside an unquoted field under `--strict`.
    QuoteInUnquotedField { line: usize },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => {
                write!(f, "unclosed quote starting on line {}", line)
            }
            CsvError::QuoteInUnquotedField { line } => {
                write!(f, "bare quote in unquoted field on line {}", line)
            }
        }
    }
}

impl std::error::Error for CsvError {}

/// Record separator used when the document is written back out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// RFC 4180 default.
    CrLf,
    /// Convenience for tools that only speak Unix line endings.
    Lf,
}

impl LineEnding {
    /// The literal bytes this separator stands for.
    pub fn as_str(self) -> &'static str {
        match self {
            LineEnding::CrLf => "\r\n",
            LineEnding::Lf => "\n",
        }
    }
}

/// Split a document into records of raw field values.
///
/// With `strict` disabled a stray quote is kept as data instead of failing,
/// which matches what most spreadsheet exports actually contain.
pub fn parse(input: &str, strict: bool) -> Result<Vec<Vec<String>>, CsvError> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut quote_line = 0usize;
    let mut line = 1usize;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            match c {
                '"' => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                    }
                }
                '\n' => {
                    field.push('\n');
                    line += 1;
                }
                other => field.push(other),
            }
            continue;
        }
        match c {
            '"' => {
                if field.is_empty() {
                    in_quotes = true;
                    quote_line = line;
                } else if strict {
                    return Err(CsvError::QuoteInUnquotedField { line });
                } else {
                    field.push('"');
                }
            }
            ',' => record.push(std::mem::take(&mut field)),
            '\r' | '\n' => {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                line += 1;
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
            }
            other => field.push(other),
        }
    }

    if in_quotes {
        return Err(CsvError::UnclosedQuote { line: quote_line });
    }
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    Ok(records)
}

/// Whether a value has to be wrapped in quotes to survive a round trip.
pub fn needs_quotes(field: &str) -> bool {
    field.contains(',')
        || field.contains('"')
        || field.contains('\n')
        || field.contains('\r')
        || field.starts_with(' ')
        || field.ends_with(' ')
}

/// Quote a single value, doubling any quote characters inside it.
pub fn encode_field(field: &str) -> String {
    if needs_quotes(field) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Rewrite a whole document with canonical quoting.
pub fn requote(input: &str, ending: LineEnding, strict: bool) -> Result<String, CsvError> {
    let records = parse(input, strict)?;
    let mut out = String::new();
    for (index, record) in records.iter().enumerate() {
        if index > 0 {
            out.push_str(ending.as_str());
        }
        for (field_index, field) in record.iter().enumerate() {
            if field_index > 0 {
                out.push(',');
            }
            out.push_str(&encode_field(field));
        }
    }
    if !records.is_empty() {
        out.push_str(ending.as_str());
    }
    Ok(out)
}
