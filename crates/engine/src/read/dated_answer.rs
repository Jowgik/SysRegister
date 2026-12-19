//! What the business-date read answers.

use super::state::State;
use seal::head::SignedHead;
use seal::tree::Proof;

/// What the business-date read answers (docs/design/business-date.md, steps 8 and "What the read answers when no version was in
/// force"): the version that stood at the date with its state, proof and anchored heads, or the explicit absence of one. A case of
/// its own, so no caller reads an absence as a version with no facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dated {
    /// A version stood at the date.
    Stood(Box<Proven>),
    /// The wall had a head at the date and no version of the unit stood dated by then.
    Absent,
}

/// A version that stood at a business date, held with everything that proves it. Made only by `Walls::as_of_date`, after the proof
/// and both anchored heads hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proven {
    pub(super) version: record::state::VersionRow<base::mark::Read>,
    pub(super) date: i64,
    pub(super) state: State,
    pub(super) sealing: seal::block::Block,
    pub(super) sealing_head: SignedHead,
    pub(super) proof: Proof,
    pub(super) head: seal::block::Block,
    pub(super) head_signed: SignedHead,
}

impl Proven {
    /// The version in force at the date.
    #[must_use]
    pub const fn version(&self) -> &record::state::VersionRow<base::mark::Read> {
        &self.version
    }

    /// The business date in force on the version.
    #[must_use]
    pub const fn date(&self) -> i64 {
        self.date
    }

    /// The unit's state at the version, as its chain's prefix rebuilds it.
    #[must_use]
    pub const fn state(&self) -> &State {
        &self.state
    }

    /// The block that sealed the version.
    #[must_use]
    pub const fn sealing(&self) -> &seal::block::Block {
        &self.sealing
    }

    /// The sealer's anchored head of the version's block.
    #[must_use]
    pub const fn sealing_head(&self) -> &SignedHead {
        &self.sealing_head
    }

    /// The proof of the version's leaf among the leaves its block wrote in the unit versions table.
    #[must_use]
    pub const fn proof(&self) -> &Proof {
        &self.proof
    }

    /// The wall's head at the date: the last block committed at or before it.
    #[must_use]
    pub const fn head(&self) -> &seal::block::Block {
        &self.head
    }

    /// The sealer's anchored head of the wall's head at the date.
    #[must_use]
    pub const fn head_signed(&self) -> &SignedHead {
        &self.head_signed
    }
}
