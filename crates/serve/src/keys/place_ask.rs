//! The ask of a key's place.

use base::id::{self, Uuid};
use contract::refusal::Refusal;
use contract::wire::{self, ProofBody};

/// The ask of `GET /v1/keys/{key}/place`: the key, and the proof it signed in the `jowgik-proof` header. The proof's claim names the
/// wall the secret holds and the key's origin and id; its agent is whatever the client puts there, as it does not know the agent yet
/// (it is what this route answers), and is not held to the key's.
#[derive(Debug)]
pub struct PlaceAsk {
    pub(super) key: Uuid,
    pub(super) proof: ProofBody,
}

impl PlaceAsk {
    /// The ask of the key `key`, as the route's path names it, and the proof in `header`.
    ///
    /// # Errors
    /// The abstract unit's refusal of the id; `BodyNotJson` for a header that is not a proof.
    pub fn parse(header: &[u8], key: &str) -> Result<Self, Refusal> {
        Ok(Self { key: id::parse(key)?, proof: wire::json(header)? })
    }

    /// The key asked about, which the ask is counted under.
    #[must_use]
    pub const fn key(&self) -> Uuid {
        self.key
    }

    /// The proof the ask carries.
    #[must_use]
    pub const fn proof(&self) -> &ProofBody {
        &self.proof
    }
}
