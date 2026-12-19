//! The fields of a unit's identity in a version's leaf.

use super::modding::Modding;
use super::under::Under;
use base::id::Uuid;
use base::leaf::Field;

impl Under {
    /// The fields of a unit's identity a version's leaf commits to: the unit and, in its first version, what it is realized under
    /// (the name of its kind and the version of it, held once in its start row: design.md 4.7, "a unit's hash covers the kind and
    /// version it holds"). A later version holds them absent: it commits to the first through the leaf before it (4.6: "a record
    /// unit's hash is its version chain"). The one place the kind enters a leaf, as the node's `identity` is for a node. The unit's own
    /// mod is part of what it is realized under (founder-rulings.md, 2026-11-19, "do A"), so the first leaf commits to its class and
    /// body as well, each absent for a unit with no mod.
    pub(crate) fn identity(&self, unit: Uuid, version: i64) -> [Field<'_>; 5] {
        if version == crate::version::FIRST {
            let (class, body) = match self.modding() {
                Modding::Modded(modded) => (Field::Int(modded.class()), Field::Bytes(modded.body().into())),
                Modding::Unmodded => (Field::Absent, Field::Absent),
            };
            [Field::Id(unit), Field::Text(self.name().into()), Field::Int(self.version()), class, body]
        } else {
            [Field::Id(unit), Field::Absent, Field::Absent, Field::Absent, Field::Absent]
        }
    }
}
