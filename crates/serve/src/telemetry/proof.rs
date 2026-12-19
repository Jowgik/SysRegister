//! A proof a request presented, as the proof door found it.

use super::used::Used;
use base::id::Uuid;

/// A proof a request presented, as the proof door found it.
#[derive(Debug)]
pub enum Proof {
    /// It held: the wall, key and agent it proved, and the use of the key's limit.
    Proven {
        /// The wall it proved on.
        wall: Uuid,
        /// The key it proved with.
        key: Uuid,
        /// The agent its claim names.
        agent: Uuid,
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
