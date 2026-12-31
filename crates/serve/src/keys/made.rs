//! A key of the developer being made.

use super::half::Half;
use crate::deploy::Target;
use base::id;
use contract::refusal::Refusal;
use contract::secret;
use std::fmt;
use trigger::key::{KeyMeta, OriginKey};
use zeroize::Zeroizing;

/// A key of the developer being made: its seed, which goes into the reply and nowhere else, and its public half.
pub struct Made {
    pub(super) target: Target,
    pub(super) seed: Zeroizing<[u8; secret::BYTES]>,
    pub(super) half: Half,
    pub(super) meta: KeyMeta,
}

impl fmt::Debug for Made {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Made").field("target", &self.target).field("half", &self.half).finish_non_exhaustive()
    }
}

impl Made {
    /// A key of `target` made from a fresh seed of the system's randomness, its origin and its id issued now, for the actor its
    /// metadata names.
    pub(crate) fn drawn(target: &Target, meta: KeyMeta) -> Result<Self, Refusal> {
        let seed = secret::drawn()?;
        let public = OriginKey::public_of(seed.as_slice())?;
        Ok(Self { target: target.clone(), seed, half: Half { origin: id::issue(), key: id::issue(), public, agent: id::issue(), meta: Some(meta.clone()) }, meta })
    }

    /// Its public half, which a wall holds, with its metadata.
    pub(crate) fn half(&self) -> Half {
        self.half.clone()
    }
}
