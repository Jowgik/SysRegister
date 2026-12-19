//! Where the engine reads the signed heads.

use crate::walls::no_heads::NoHeads;
use seal::head::HeadSource;
use std::sync::Arc;

/// Where the engine reads the heads the sealer signed, and the sealer's public key they are checked against (design.md E5).
/// It is the read side only: the engine holds no signing key and no write to the head store.
#[derive(Debug, Clone)]
pub struct Anchor {
    heads: Arc<dyn HeadSource>,
    key: ed25519_dalek::VerifyingKey,
}

impl Anchor {
    /// The head store `heads`, read through its read trait, and the sealer's key `key`.
    #[must_use]
    pub fn new(heads: Arc<dyn HeadSource>, key: ed25519_dalek::VerifyingKey) -> Self {
        Self { heads, key }
    }

    /// The anchor of a database that is a different store than the one these heads are of, a replay's: the same sealer key, over a
    /// head store that holds no head of any wall, so a fresh chain is never checked against a live wall's signed head.
    #[must_use]
    pub fn of_replay(&self) -> Self {
        Self { heads: Arc::new(NoHeads::OfAReplay), key: self.key }
    }

    /// The head store's read side.
    pub(crate) fn heads(&self) -> &dyn HeadSource {
        &*self.heads
    }

    /// The sealer's public key.
    pub(crate) const fn key(&self) -> &ed25519_dalek::VerifyingKey {
        &self.key
    }
}
