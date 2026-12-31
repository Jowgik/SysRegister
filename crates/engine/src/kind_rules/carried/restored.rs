//! Is a sealed act's carried version read back.

use crate::kind_rules::carried::act::Act;
use crate::kind_rules::carried::source::Restores;
use crate::kind_rules::row::Declaration;
use base::mark::Read;

/// A sealed act's carried version read back: the declaration row it holds and which of the two acts carried it, as the sealed `Act` case,
/// so no caller compares the text the act states itself by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Restored {
    pub(super) act: Act,
    pub(super) row: Declaration<Read>,
    pub(super) restores: Restores,
}

impl Restored {
    /// The earlier version the carried one restores.
    #[must_use]
    pub const fn restores(&self) -> &Restores {
        &self.restores
    }

    /// Which act carried the version.
    #[must_use]
    pub fn act(&self) -> Act {
        self.act.clone()
    }

    /// The declaration row of the version.
    #[must_use]
    pub const fn row(&self) -> &Declaration<Read> {
        &self.row
    }

    /// The declaration row of the version, taken.
    #[must_use]
    pub fn into_row(self) -> Declaration<Read> {
        self.row
    }
}
