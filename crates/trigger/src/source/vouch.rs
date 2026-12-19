//! The reading of what stands behind a trigger.

use super::behind::Behind;
use super::origin::Source;
use base::id::Uuid;

/// What stands behind a trigger, read from the trigger: the key that signed it, or the wall whose writer started it for a kind.
/// `key` names it in both cases with one id, so a reader that wants only the id does not match on the source; `signed` and
/// `caused` give what each case holds. Lent by its trigger, never made outside this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vouch<'a> {
    source: &'a Source,
    wall: Uuid,
}

impl<'a> Vouch<'a> {
    /// The vouching of the trigger of `wall` whose source is `source`.
    pub(crate) const fn of(source: &'a Source, wall: Uuid) -> Self {
        Self { source, wall }
    }

    /// What stands behind the trigger: the key that signed it, or, where a kind caused it and no key signed, the wall itself,
    /// whose own writer started it (the claim of such a trigger names the wall as its origin).
    #[must_use]
    pub const fn behind(&self) -> Behind {
        match self.source {
            Source::Signed(proof) => Behind::Key(proof.key()),
            Source::Caused(_caused) => Behind::Wall(self.wall),
        }
    }

    /// The source behind the trigger: the proof of a key, or the cause of a kind.
    #[must_use]
    pub const fn source(&self) -> &'a Source {
        self.source
    }
}
