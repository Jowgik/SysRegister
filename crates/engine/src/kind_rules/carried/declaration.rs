//! Gives the declaration row a carried version is held by.

use crate::kind_rules::carried::version::Carried;
use crate::kind_rules::row::Declaration;
use base::id::Uuid;

impl Carried {
    /// The declaration row the judge and the kinds in memory hold the version by, under the transaction `tx` and the wall.
    #[must_use]
    pub fn row(&self, wall: Uuid, tx: Uuid) -> Declaration<base::mark::Read> {
        Declaration::of(wall, tx, self.held.clone()).projected(self.project).acting(self.act())
    }
}
