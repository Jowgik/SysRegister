//! A request's body kept unread until its proof is proven.

use contract::refusal::Refusal;
use contract::wire;
use serde::de::DeserializeOwned;
use std::marker::PhantomData;

/// The bytes of a body sent as the wire type `T`, not read yet: a signed route proves the bytes before anything in them is read. They
/// are read as `T` and as nothing else, and `T` is the type the route table lists (`route::body`), so what the contract shows of a
/// body is what its route reads.
#[derive(Debug)]
pub struct Sent<T> {
    bytes: Vec<u8>,
    body: PhantomData<T>,
}

impl<T: DeserializeOwned> Sent<T> {
    /// The body as it came.
    pub(crate) fn of(bytes: &[u8]) -> Self {
        Self { bytes: bytes.to_vec(), body: PhantomData }
    }

    /// The body read.
    ///
    /// # Errors
    /// `BodyNotJson` for bytes that are not the JSON of a `T`.
    pub(crate) fn read(&self) -> Result<T, Refusal> {
        wire::json(&self.bytes)
    }
}
