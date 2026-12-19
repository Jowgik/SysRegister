//! What the front saw of one request while it answers it.

use super::client::Client;
use super::proof::Proof;
use super::used::Used;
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
}

impl Seen {
    /// The first proof that held: the wall, key and agent the request is of.
    pub(super) fn of(&self) -> Option<(Uuid, Uuid, Uuid)> {
        self.proofs.iter().find_map(|proof| match proof {
            Proof::Proven { wall, key, agent, .. } => Some((*wall, *key, *agent)),
            Proof::Refused { .. } => None,
        })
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
                Used::Within { .. } => false,
            },
            Proof::Refused { .. } => false,
        })
    }
}
