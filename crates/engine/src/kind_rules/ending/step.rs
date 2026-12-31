//! Says which step of a kind's end an act takes.

use crate::kind_rules::refusal::Rule;

/// Which step of a kind's end an act takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndStep {
    /// The kind enters deprecation: it ends `base::limits::KIND_DEPRECATION_MONTHS` months after the act's recorded time.
    Deprecated,
    /// The deprecated kind ends at this time in place of the end it had.
    EndsAt(i64),
    /// The deprecated kind is in force again, with no end.
    Kept,
}

// The number an act states its step by, given once and never moved.
base::numbered!(
    data EndStep, number, EndStepCase, Rule::BodyMalformed,
    EndStep::Deprecated = 1 as Deprecated,
    EndStep::EndsAt(_) = 2 as EndsAt,
    EndStep::Kept = 3 as Kept,
);
