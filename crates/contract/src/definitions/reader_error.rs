//! Turns a JSON reader's error into a refusal of the definitions.

use crate::definitions::Fault;
use crate::definitions::refused::Refused;

impl Refused {
    /// The refusal of a JSON reader's error: its line, and its words, which name the field when the reader knows it (a missing or an
    /// unknown field); a value of another type is named by the key on the reader's line, put before its words.
    pub(super) fn of_json(error: &serde_json::Error, text: &str) -> Self {
        let fault = match error.classify() {
            serde_json::error::Category::Io | serde_json::error::Category::Syntax | serde_json::error::Category::Eof => Fault::NotJson,
            serde_json::error::Category::Data => Fault::ShapeWrong,
        };
        let words = error.to_string();
        let keyed = Self::key_on(text, error.line()).filter(|_key| fault == Fault::ShapeWrong && !words.contains('`'));
        let field = match keyed {
            Some(key) => format!("{key}: {words}"),
            None => words,
        };
        Self { fault, line: error.line(), field }
    }

    /// The key a line of `text` starts with: its first quoted word, when a colon follows it.
    fn key_on(text: &str, line: usize) -> Option<&str> {
        let row = text.lines().nth(line.checked_sub(1)?)?;
        let (_before, rest) = row.split_once('"')?;
        let (key, after) = rest.split_once('"')?;
        if after.trim_start().starts_with(':') { Some(key) } else { None }
    }
}
