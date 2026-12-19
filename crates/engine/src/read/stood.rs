//! A version that stood at a date with its proof.

/// A unit's version that stood at a business date, with the wall's head at that date and the block that sealed the version, held
/// together (`seal::verify::Included`) and proven by the version's leaf in that block. Made only by `Stood::at`, which finds the
/// head's number, takes both blocks from the wall's intact chain and runs `Included::proves`, so no value of this type is a row
/// without a head behind it (founder-rulings.md, 2026-11-29, "A confirmed": "returns the head of that instant and the path
/// proving the row is included in it").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stood<'a> {
    pub(super) included: seal::verify::Included<'a>,
    pub(super) version: &'a record::state::VersionRow<base::mark::Read>,
}

impl<'a> Stood<'a> {
    /// The wall's head at the date.
    #[must_use]
    pub const fn head(&self) -> &'a seal::block::Block {
        self.included.head()
    }

    /// The block that sealed the version.
    #[must_use]
    pub const fn sealing(&self) -> &'a seal::block::Block {
        self.included.sealing()
    }

    /// The version that stood at the date.
    #[must_use]
    pub const fn version(&self) -> &'a record::state::VersionRow<base::mark::Read> {
        self.version
    }
}
