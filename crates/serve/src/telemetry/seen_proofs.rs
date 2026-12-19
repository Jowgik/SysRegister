//! The noting of each proof a request presents.

use super::proof::Proof;
use super::seen::Seen;
use super::used::Used;
use crate::caller::Caller;
use base::id::Uuid;

impl Seen {
    /// A proof that held, and the use of its key's limit.
    pub(crate) fn proven(&mut self, caller: &Caller, used: &Used) {
        self.proofs.push(Proof::Proven { wall: caller.wall(), key: caller.key(), agent: caller.agent(), used: used.clone() });
    }

    /// A proof that did not hold, on `wall` when the front holds it.
    pub(crate) fn refused(&mut self, wall: Option<Uuid>, code: &'static str) {
        self.proofs.push(Proof::Refused { wall, code });
    }
}
