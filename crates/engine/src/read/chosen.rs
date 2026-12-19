//! The version chosen at a business date.

/// The version in force at a business date and the date it was chosen at. Made only by `in_force`, so `Stood::on` proves the
/// version the one rule chose and no other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen<'a> {
    pub(super) version: &'a record::state::VersionRow<base::mark::Read>,
    pub(super) date: i64,
    pub(super) at: i64,
}

impl<'a> Chosen<'a> {
    /// The version in force.
    #[must_use]
    pub const fn version(&self) -> &'a record::state::VersionRow<base::mark::Read> {
        self.version
    }

    /// The business date in force on the version.
    #[must_use]
    pub const fn date(&self) -> i64 {
        self.date
    }

    /// The business date the read asked for.
    #[must_use]
    pub const fn at(&self) -> i64 {
        self.at
    }
}
