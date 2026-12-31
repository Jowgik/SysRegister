//! Reads a stored block back from its answer.

use crate::anchored::declaring::{BlockAnswer, EntryAnswer};
use crate::refusal::Refusal;
use crate::wire::bytes;
use base::leaf;
use engine::refusal::Refusal as EngineRefusal;
use seal::block::{Entry, Previous, Stored};
use seal::table::Table;

impl BlockAnswer {
    /// The block this answer shows, read back by the seal's one parse (`Stored::parse`): the inverse of `of`. Its head is the one the
    /// answer states, not checked here; `seal::verify::Chain::intact` checks it and its place in the chain.
    ///
    /// # Errors
    /// The abstract unit's refusal of the wall's id, its `LeafNotThirtyTwoBytes` for a head or root of another length and its
    /// `TableUnknown` for a name of no table; `NotBase64` for a head or root that is not base64; the seal's `SequenceNotPositive`,
    /// `CountNotPositive`, `BlockWithoutEntries` or `TableRepeated`, through the engine.
    pub fn stored(&self) -> Result<Stored, Refusal> {
        let previous = match &self.previous {
            None => Previous::First,
            Some(head) => Previous::After(leaf::parse(&bytes(head)?)?),
        };
        let entries = self.entries.iter().map(EntryAnswer::sealed).collect::<Result<Vec<_>, Refusal>>()?;
        let (wall, wall_root, head) = (base::id::parse(&self.wall)?, leaf::parse(&bytes(&self.wall_root)?)?, leaf::parse(&bytes(&self.head)?)?);
        Stored::parse(wall, self.sequence, previous, wall_root, entries, head).map_err(|refused| Refusal::from(EngineRefusal::from(refused)))
    }
}

impl EntryAnswer {
    /// The table this answer names, with what the commit wrote in it.
    fn sealed(&self) -> Result<(Table, Entry), Refusal> {
        let entry = Entry::of(self.count, leaf::parse(&bytes(&self.root)?)?).map_err(|refused| Refusal::from(EngineRefusal::from(refused)))?;
        Ok((Table::from_name(&self.table)?, entry))
    }
}
