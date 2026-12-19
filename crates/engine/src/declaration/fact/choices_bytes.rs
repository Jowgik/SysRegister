//! The stated values of a text as bytes.

use super::choices::Choices;
use crate::declaration::refusal::FactRefusal as Refusal;
use base::codec::{Put, Take};
use std::collections::BTreeSet;

impl Choices {
    /// The stated values appended to `put`: their count, then each text, in key order, by the one codec of the engine's bytes
    /// (`base::codec`), never joined text. The one writer of the list, which the store's cell and the declaration's hash
    /// (`encoded`) and a stored command's bytes (`Limits::put`) hold.
    pub(super) fn put_allowed(allowed: &BTreeSet<String>, put: &mut Vec<u8>) {
        put.count(allowed.len());
        for choice in allowed {
            put.text(choice);
        }
    }

    /// The stated values `put_allowed` wrote at the front of `take`, as the texts a statement takes (`StatedLimits::text_of`);
    /// `take` then holds what follows. The one reader of the list.
    pub(super) fn take_allowed(take: &mut &[u8]) -> Result<Vec<String>, base::refusal::Refusal> {
        let count = take.count()?;
        let mut read = Vec::with_capacity(count);
        for _ in 0..count {
            read.push(take.text()?.to_owned());
        }
        Ok(read)
    }

    /// The stated values as the store and the declaration's hash hold them (`put_allowed`).
    #[must_use]
    pub fn encoded(allowed: &BTreeSet<String>) -> Vec<u8> {
        let mut put = Vec::new();
        Self::put_allowed(allowed, &mut put);
        put
    }

    /// The stated values `encoded` wrote, and nothing after them.
    ///
    /// # Errors
    /// The codec's `BodyMalformed` for bytes cut short or malformed, passed up whole as the abstract unit's.
    pub fn decoded(bytes: &[u8]) -> Result<Vec<String>, Refusal> {
        let mut take: &[u8] = bytes;
        let read = Self::take_allowed(&mut take)?;
        take.end()?;
        Ok(read)
    }
}
