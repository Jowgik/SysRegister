//! What the source of a trigger is.

use super::by::By;
use super::caused::Caused;
use crate::claim::Proof;
use crate::refusal::Refusal;

/// The source of a trigger: the proof of an origin's key, or the cause of a kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// Signed by an origin's key: the proof (design.md E1).
    Signed(Proof),
    /// Started by the writer, caused by a kind: no key signs it.
    Caused(Caused),
}

// A source's case, signed or caused by one case of `By`, numbered once, here: the triggers table and a recorded command each hold
// a source's case by this number and read it back by `SourceCase::from_number`.
base::numbered!(
    data Source, number, SourceCase, Refusal::SourceCaseUnknown | SentSourceCaseUnknown,
    Source::Signed(_) = 1 as Signed,
    Source::Caused(Caused { by: By::Time(_), .. }) = 2 as Time,
    Source::Caused(Caused { by: By::Act(_), .. }) = 3 as Act,
    Source::Caused(Caused { by: By::TimeOn { .. }, .. }) = 4 as TimeOn,
    Source::Caused(Caused { by: By::ActOn { .. }, .. }) = 5 as ActOn,
);
