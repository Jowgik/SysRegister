//! A node as held.

use base::id::Uuid;
use std::collections::BTreeMap;

/// A node as held: its state and its members, each with the member's own state. Not checked until a kind judges it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub(super) state: String,
    pub(super) members: BTreeMap<Uuid, String>,
}

impl Node {
    /// A node in `state` with no member yet.
    #[must_use]
    pub fn in_state(state: &str) -> Self {
        Self { state: state.to_owned(), members: BTreeMap::new() }
    }

    /// The node with `member`, in `state`, among its members.
    #[must_use]
    pub fn with(mut self, member: Uuid, state: &str) -> Self {
        let _before = self.members.insert(member, state.to_owned());
        self
    }

    /// The node's state.
    #[must_use]
    pub fn state(&self) -> &str {
        &self.state
    }

    /// The node's members.
    pub fn members(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.members.keys().copied()
    }
}
