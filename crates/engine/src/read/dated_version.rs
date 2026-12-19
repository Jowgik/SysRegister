//! A version with the business date in force on it.

/// A version of one unit's chain with the business date in force on it: the value the kind's marked fact holds once the chain's
/// facts up to and with this version are applied, decoded as a time. Made only by `dates_in_force`, so a date is never one the
/// read invented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InForce<'a> {
    pub(super) version: &'a record::state::VersionRow<base::mark::Read>,
    pub(super) date: i64,
}

impl<'a> InForce<'a> {
    /// The version.
    #[must_use]
    pub const fn version(&self) -> &'a record::state::VersionRow<base::mark::Read> {
        self.version
    }

    /// The business date in force on it, microseconds since 1970.
    #[must_use]
    pub const fn date(&self) -> i64 {
        self.date
    }
}
