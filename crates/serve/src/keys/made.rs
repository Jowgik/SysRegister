//! A key of the developer being made.

use super::half::Half;
use crate::deploy::Target;
use base::id;
use contract::refusal::Refusal;
use contract::secret;
use std::fmt;
use trigger::key::OriginKey;
use zeroize::Zeroizing;

/// A key of the developer being made: its seed, which goes into the reply and nowhere else, and its public half.
pub struct Made {
    pub(super) target: Target,
    pub(super) seed: Zeroizing<[u8; secret::BYTES]>,
    pub(super) half: Half,
}

impl fmt::Debug for Made {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Made").field("target", &self.target).field("half", &self.half).finish_non_exhaustive()
    }
}

impl Made {
    /// A key of `target` made from a fresh seed of the system's randomness, its origin and its id issued now.
    pub(crate) fn drawn(target: Target) -> Result<Self, Refusal> {
        let seed = secret::drawn()?;
        let public = OriginKey::public_of(seed.as_slice())?;
        Ok(Self { target, seed, half: Half { origin: id::issue(), key: id::issue(), public } })
    }

    /// Its public half, which a wall holds.
    pub(crate) fn half(&self) -> Half {
        self.half.clone()
    }
}
