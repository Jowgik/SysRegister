//! Finds the line of the text a refusal is on.

use crate::definitions::refused::Refused;

impl Refused {
    /// The same refusal on the line the text holds `anchors` at: each anchor is a quoted name searched for after the one before it.
    #[must_use]
    pub fn lined(self, text: &str, anchors: &[&str]) -> Self {
        self.lined_at(text, anchors, Occurrence::First)
    }

    /// The same refusal on the line of the last anchor's second occurrence: a name that is repeated is refused at its repeat.
    #[must_use]
    pub(super) fn lined_again(self, text: &str, anchors: &[&str]) -> Self {
        self.lined_at(text, anchors, Occurrence::Second)
    }

    /// The same refusal on the line the last of `anchors` is found at, its `occurrence`.
    fn lined_at(mut self, text: &str, anchors: &[&str], occurrence: Occurrence) -> Self {
        // The text from the last anchor found on: a part of the text, never an offset into it, so no place is added up.
        let mut rest = text;
        for anchor in anchors {
            if let Some(found) = found_in(rest, &quoted(anchor)) {
                rest = found;
            }
        }
        match (occurrence, anchors.last()) {
            (Occurrence::Second, Some(anchor)) => {
                let name = quoted(anchor);
                if let Some(past) = rest.strip_prefix(name.as_str()) {
                    rest = past;
                    if let Some(again) = found_in(past, &name) {
                        rest = again;
                    }
                }
            }
            (Occurrence::Second, None) | (Occurrence::First, Some(_) | None) => {}
        }
        self.line = match text.strip_suffix(rest) {
            Some(before) => before.split('\n').count(),
            None => 1,
        };
        self
    }
}

/// An anchor as the text writes it: a name between its quotes.
fn quoted(anchor: &str) -> String {
    format!("\"{anchor}\"")
}

/// `text` from the first place it holds `name` on, or none when it does not hold it.
fn found_in<'t>(text: &'t str, name: &str) -> Option<&'t str> {
    let (before, _after) = text.split_once(name)?;
    text.strip_prefix(before)
}

/// Which occurrence of a name a refusal's line is read at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Occurrence {
    /// The first one found after the anchor before it.
    First,
    /// The second one: the repeat of a name that is named twice.
    Second,
}
