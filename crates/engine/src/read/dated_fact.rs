//! A fact that stood at a date with its proof.

/// A fact of the kind's marked business date that stood at a business date, with the wall's head at that date and the block
/// that sealed the version carrying the fact, held together (`seal::verify::Included`). Made only by `DatedFact::proven`, which
/// holds the fact to its version and runs `Included::proves`, so no value of this type is a fact without a head behind it
/// (founder-rulings.md, 2026-11-29, "D1": "it takes the kind's marked date fact, finds the head at that date, proves the row is
/// included, and refuses a date with no head").
///
/// The fact hangs on its version's transaction (`FactRow`'s reach, `Table::UnitVersions`, cover nothing) and a version's leaf
/// commits the fact's fields, so proving the version's leaf in the block that sealed it, which the head holds, proves the fact is
/// included in the head, and the fact is held to that version by wall, unit and transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedFact<'a> {
    pub(super) included: seal::verify::Included<'a>,
    pub(super) version: &'a record::state::VersionRow<base::mark::Read>,
    pub(super) fact: &'a record::fact::FactRow<base::mark::Read>,
}

impl<'a> DatedFact<'a> {
    /// The wall's head at the date.
    #[must_use]
    pub const fn head(&self) -> &'a seal::block::Block {
        self.included.head()
    }

    /// The block that sealed the version carrying the fact.
    #[must_use]
    pub const fn sealing(&self) -> &'a seal::block::Block {
        self.included.sealing()
    }

    /// The version carrying the fact.
    #[must_use]
    pub const fn version(&self) -> &'a record::state::VersionRow<base::mark::Read> {
        self.version
    }

    /// The fact.
    #[must_use]
    pub const fn fact(&self) -> &'a record::fact::FactRow<base::mark::Read> {
        self.fact
    }
}
