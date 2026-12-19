//! Whether a read reaches a unit.

use crate::grant::reach::Reach;
use crate::grant::read_scope::ReadScope;
use base::id::Uuid;

impl ReadScope {
    /// Whether the read grant reaches `unit`: a `Reach::Wall` attribute reaches every unit, a `Reach::Units` attribute only one the
    /// agent owns or holds authority over. A unit no opened attribute reaches is not listed.
    #[must_use]
    pub fn reaches(&self, unit: Uuid) -> bool {
        self.opens.values().any(|reach| match *reach {
            Reach::Wall => true,
            Reach::Units => self.owns.contains(&unit),
        })
    }

    /// Whether the fact of `attribute` of `unit` may be returned: an opened attribute whose reach covers the unit.
    #[must_use]
    pub fn reads(&self, attribute: Uuid, unit: Uuid) -> bool {
        match self.opens.get(&attribute) {
            Some(Reach::Wall) => true,
            Some(Reach::Units) => self.owns.contains(&unit),
            None => false,
        }
    }

    /// Whether the read grant reaches every unit of the wall: an opened attribute whose reach is the wall. A list of units held to
    /// such a grant needs no unit's own check.
    #[must_use]
    pub fn reaches_wall(&self) -> bool {
        self.opens.values().any(|reach| *reach == Reach::Wall)
    }
}
