//! A fact offered to the dated read.

use super::claim::Claim;

/// A fact offered to the dated read with the version that carries it and the claim of where that version's leaf was sealed. The
/// read holds the fact to the version's wall, unit and transaction and checks the claim, so the three travel together and the
/// read's signature names one type (`type_complexity` refuses the tuple).
#[derive(Debug, Clone)]
pub struct DatedSource<'a> {
    pub(super) fact: &'a record::fact::FactRow<base::mark::Read>,
    pub(super) version: &'a record::state::VersionRow<base::mark::Read>,
    pub(super) claim: Claim<'a>,
}

impl<'a> DatedSource<'a> {
    /// A fact, the version that carries it, and the claim of the block and place where that version's leaf was sealed.
    #[must_use]
    pub const fn of(
        fact: &'a record::fact::FactRow<base::mark::Read>,
        version: &'a record::state::VersionRow<base::mark::Read>,
        claim: Claim<'a>,
    ) -> Self {
        Self { fact, version, claim }
    }
}
