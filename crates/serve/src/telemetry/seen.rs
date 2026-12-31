//! What the front saw of one request while it answers it.

use super::client::Client;
use super::proof::Proof;
use super::used::Used;
use crate::caller::Caller;
use base::id::Uuid;
use std::time::Instant;

/// What the front saw of one request while it answers it: its head (its method, the route that reads it, its client), when the front
/// began to answer it, and the proofs it presented, in the order they were proven.
#[derive(Debug)]
pub struct Seen {
    pub(super) method: String,
    pub(super) route: Option<String>,
    pub(super) client: Client,
    pub(super) began: Instant,
    pub(super) proofs: Vec<Proof>,
    /// The wall the request's path names, when the front holds it: where a request no proof proved is counted (docs/defects.md row 133).
    pub(super) named: Option<Uuid>,
}

impl Seen {
    /// The wall `wall` the request's path names, when the front holds it, counted on that wall when no proof proved the request.
    #[must_use]
    pub(crate) fn naming(mut self, wall: Option<Uuid>) -> Self {
        self.named = wall;
        self
    }

    /// The wall the request's path named, when the front holds it.
    pub(crate) fn named_wall(&self) -> Option<Uuid> {
        self.named
    }

    /// The caller the first proof that held proved: whom the request is of.
    pub(super) fn of(&self) -> Option<&Caller> {
        self.proofs.iter().find_map(|proof| match proof {
            Proof::Proven { caller, .. } => Some(caller),
            Proof::Refused { .. } => None,
        })
    }

    /// The wall the first proof held on, when one did.
    pub(crate) fn wall(&self) -> Option<Uuid> {
        self.of().map(Caller::wall)
    }

    /// Whether a key proved the request and none that did had made its limit: the request was let in.
    pub(crate) fn within_limit(&self) -> bool {
        self.of().is_some() && !self.over_limit()
    }

    /// Whether a proven key had made its limit in the second.
    pub(super) fn over_limit(&self) -> bool {
        self.proofs.iter().any(|proof| match proof {
            Proof::Proven { used, .. } => match used {
                Used::Over { .. } => true,
                Used::Within { .. } | Used::Unlimited { .. } => false,
            },
            Proof::Refused { .. } => false,
        })
    }
}
