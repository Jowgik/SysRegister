//! The parts of a request a route's parser reads.

use crate::ops;
use crate::route::Sent;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, Asked};
use serde::de::DeserializeOwned;
use trigger::claim::Received;

/// One request as it came, unread: every route's parser takes its parts from here.
#[derive(Debug)]
pub struct Asking<'a> {
    pub(super) method: &'a str,
    pub(super) path: &'a str,
    pub(super) target: &'a str,
    pub(super) query: Option<&'a str>,
    pub(super) proof: Option<&'a [u8]>,
    pub(super) body: &'a [u8],
    pub(super) platform: Uuid,
}

impl<'a> Asking<'a> {
    /// The proof header.
    ///
    /// # Errors
    /// `ProofMissing` for a request that carries none.
    pub(super) fn needed(&self) -> Result<&'a [u8], Refusal> {
        self.proof.ok_or(Refusal::ProofMissing)
    }

    /// The portal's proof over the request and its body.
    ///
    /// # Errors
    /// `ProofMissing`; the proof's refusals.
    pub(super) fn ordered(&self) -> Result<Received, Refusal> {
        wire::ProofBody::platform(self.needed()?, self.platform, self.method, self.target, self.body)
    }

    /// The portal's proof over a read, whose body is signed as none.
    ///
    /// # Errors
    /// As `ordered`.
    pub(super) fn ordered_read(&self) -> Result<Received, Refusal> {
        wire::ProofBody::platform(self.needed()?, self.platform, self.method, self.target, &[])
    }

    /// The proof of a key of `wall` over the request's method, target and body.
    ///
    /// # Errors
    /// `ProofMissing`; as `ops::signed_received`.
    pub(super) fn signed(&self, wall: Uuid, asked: Asked) -> Result<Received, Refusal> {
        ops::signed_received(self.needed()?, wall, asked, self.method, self.target, self.body)
    }

    /// The proof of a key of `wall` over the request's method, path alone and body.
    ///
    /// # Errors
    /// As `signed`.
    pub(super) fn signed_path(&self, wall: Uuid, asked: Asked) -> Result<Received, Refusal> {
        ops::signed_received(self.needed()?, wall, asked, self.method, self.path, self.body)
    }

    /// The query, kept as text for the route's handler.
    pub(super) fn query(&self) -> Option<String> {
        self.query.map(String::from)
    }

    /// The body, kept unread until its proof is proven, as the wire type `T` the route table lists for the route.
    pub(super) fn body<T: DeserializeOwned>(&self) -> Sent<T> {
        Sent::of(self.body)
    }
}
