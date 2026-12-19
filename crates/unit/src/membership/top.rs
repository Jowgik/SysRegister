//! A count's upper bound.

use crate::refusal::Refusal;

/// A count's upper bound: none, or at most this many.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Top {
    /// No upper bound.
    Unbounded,
    /// At most this many.
    AtMost(usize),
}

// An upper bound's number in a count's bytes, given once and never moved.
base::numbered!(data Top, number, TopCase, Refusal::BodyMalformed, Top::Unbounded = 1 as Unbounded, Top::AtMost(_) = 2 as AtMost);
