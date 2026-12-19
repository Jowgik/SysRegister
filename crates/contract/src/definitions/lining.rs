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
        let mut from = 0_usize;
        for (place, anchor) in anchors.iter().enumerate() {
            let quoted = format!("\"{anchor}\"");
            let last = place.saturating_add(1) == anchors.len();
            let passes: usize = match (last, &occurrence) {
                (true, Occurrence::Second) => 2,
                (true, Occurrence::First) | (false, Occurrence::First | Occurrence::Second) => 1,
            };
            for pass in 0..passes {
                if let Some(found) = text.get(from..).and_then(|rest| rest.split_once(quoted.as_str())).map(|(before, _after)| before.len()) {
                    from = from.saturating_add(found);
                    if pass.saturating_add(1) < passes {
                        from = from.saturating_add(quoted.len());
                    }
                }
            }
        }
        self.line = match text.get(..from) {
            Some(before) => before.split('\n').count(),
            None => 1,
        };
        self
    }
}

/// Which occurrence of a name a refusal's line is read at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Occurrence {
    /// The first one found after the anchor before it.
    First,
    /// The second one: the repeat of a name that is named twice.
    Second,
}
