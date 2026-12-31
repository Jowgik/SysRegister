//! The mark a kind puts on each of its facts.

use crate::refusal::Refusal;

/// Whether a fact of a kind carries personal data (founder, 2026-11-16: "yes, sensitive. sensitive can work for any unit,
/// block, module"; design.md section 10, E6). Declared with every fact of a kind, never assumed: a kind that does not say
/// either way for a fact is no kind. The mark is the kind's; the key and the ciphertext wait on his ruling.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sensitivity {
    /// The fact is personal data.
    Sensitive,
    /// The fact is not personal data.
    NotSensitive,
}

base::numbered!(Sensitivity, number, Refusal::MarkUnknown | SentMarkUnknown, Sensitive = 1, NotSensitive = 2);
