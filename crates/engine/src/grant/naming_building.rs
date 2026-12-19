//! A naming built unit by unit.

use crate::grant::naming::Naming;
use base::id::Uuid;

impl Naming {
    /// The call also hands in the existing unit `unit` as the argument of the unit parameter `parameter` (founder, 2026-11-19: "an
    /// operation may declare a unit parameter typed by a unit kind; the caller hands an existing unit's id as a call argument"). The id is
    /// held in the call and in its stored command and is never a fact; the writer checks it (`Content::expanded`, the plan).
    #[must_use]
    pub fn with_unit(mut self, parameter: &str, unit: Uuid) -> Self {
        self.units.push((parameter.to_owned(), unit));
        self
    }
}
