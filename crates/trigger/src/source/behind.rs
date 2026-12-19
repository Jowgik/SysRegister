//! Who stands behind a trigger.

use base::id::Uuid;

/// What stands behind a trigger: the key that signed it, or the wall whose own writer started it for a kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Behind {
    /// The key that signed it.
    Key(Uuid),
    /// The wall whose writer started it.
    Wall(Uuid),
}
