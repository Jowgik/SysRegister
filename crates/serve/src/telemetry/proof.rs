//! A proof a request presented, as the proof door found it.

use super::used::Used;
use crate::caller::Caller;
use base::id::Uuid;

/// A proof a request presented, as the proof door found it.
#[derive(Debug)]
pub enum Proof {
    /// It held: the caller it proved, and the use of the key's limit.
    Proven {
        /// The caller: the key it proved with, the agent its claim names and the wall it proved on.
        caller: Caller,
        /// The use of the key's limit in the second.
        used: Used,
    },
    /// It did not hold: the wall it named when the front holds that wall, and the refusal's code.
    Refused {
        /// The wall it named, when the front holds it.
        wall: Option<Uuid>,
        /// The refusal's code.
        code: &'static str,
    },
}
