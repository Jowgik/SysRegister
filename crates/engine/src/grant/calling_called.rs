//! The operation an act that calls a kind calls.

use crate::cause::Cause;
use crate::grant::calling::Calling;
use action::operation::{Called, Operation};
use std::collections::BTreeSet;

impl Calling {
    /// What the act calls, from the primitives its content `used`: the kind's grant when the content is the kind's expansion exactly, or
    /// when it holds no primitive at all, which is a call as a caller hands it in, before the writer expands it, so the trigger of a call
    /// is held to the kind's own grant. A change set a caller gave beside the call is neither, and calls none.
    #[must_use]
    pub(crate) fn called(&self, used: &BTreeSet<Operation>) -> Called<Cause> {
        if used.is_empty() || *used == self.steps { Called::One(self.grant.clone()) } else { Called::NoSingleOne }
    }
}
