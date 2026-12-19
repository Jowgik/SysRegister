//! A proof a request carries, not yet proven.

use crate::app_users::SignInAsk;
use crate::keys::PlaceAsk;
use base::id::Uuid;
use trigger::claim::Received;

/// A proof a request carries, not yet proven: a claim on the wall it names, or a key's place read, which is proven under the key's own
/// wall (the read names only the key).
#[derive(Debug)]
pub enum Presented<'a> {
    /// A claim on `wall`.
    On {
        /// The wall the claim names.
        wall: Uuid,
        /// The claim and its proof, boxed: it is the largest by far and a presented proof is moved by value.
        received: Box<Received>,
    },
    /// A key's place read.
    Placed {
        /// The ask.
        ask: &'a PlaceAsk,
    },
    /// An app user's sign-in on `wall`, proven by its ID token under a token key of the wall.
    SigningIn {
        /// The wall the sign-in names.
        wall: Uuid,
        /// The sign-in.
        ask: &'a SignInAsk,
    },
}

impl Presented<'_> {
    /// The wall the proof names before it is proven: a claim's; none for a key's place read, whose wall is found only by proving it.
    #[must_use]
    pub const fn wall(&self) -> Option<Uuid> {
        match self {
            Self::On { wall, .. } | Self::SigningIn { wall, .. } => Some(*wall),
            Self::Placed { .. } => None,
        }
    }
}
