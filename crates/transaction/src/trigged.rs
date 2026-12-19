//! The trigger a transaction is made under.

use base::id::Uuid;
use base::mark::Read;
use trigger::Proven;

/// The trigger a transaction is made under, by its wall and its id, taken from the proven trigger itself (`by`): no caller
/// names a wall and an id for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigged {
    pub(crate) wall: Uuid,
    pub(crate) trigger: Uuid,
}

impl Trigged {
    /// The trigger `trigger` of `wall`.
    const fn of(wall: Uuid, trigger: Uuid) -> Self {
        Self { wall, trigger }
    }

    /// The proven trigger `trigger`, which only `Received::verify` makes: its wall and its id as its proof gave them.
    #[must_use]
    pub const fn by(trigger: &Proven) -> Self {
        Self::of(trigger.wall(), trigger.id())
    }

    /// The trigger `trigger` as the store holds it, read back and held to its leaf (`trigger::Row::checked`): its wall and its id.
    #[must_use]
    pub const fn stored(trigger: &trigger::Trigger<Read>) -> Self {
        Self::of(trigger.wall(), trigger.id())
    }
}
