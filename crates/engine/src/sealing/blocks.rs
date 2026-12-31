//! A wall's blocks as the store holds them.

use super::block::BlockRow;
use super::sealed::Sealed;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::Read;
use seal::verify::Chain;
use std::collections::BTreeMap;

/// A wall's blocks as the store holds them, unchecked, and the transaction each one seals.
#[derive(Debug)]
pub struct Blocks {
    pub(super) chain: Chain,
    /// The number of the block that seals each transaction and the wall's root the block holds.
    pub(super) sealed: BTreeMap<Uuid, SealedUnder>,
    /// The number of the block that seals each repeat, by its trigger.
    pub(super) repeats: BTreeMap<Uuid, i64>,
    /// The numbers of the blocks the seal could not read: each is named a block that does not hold together.
    pub(super) unreadable: Vec<i64>,
    /// Each stored block by its number: the head it holds and what it seals, so a block is read by its number, never searched.
    pub(super) numbered: BTreeMap<i64, ([u8; 32], Sealed)>,
}

impl Blocks {
    /// The blocks of `wall` the rows hold.
    ///
    /// # Errors
    /// The seal's refusal of a stored block.
    pub(super) fn of(wall: Uuid, rows: Vec<BlockRow<Read>>) -> Result<Self, Refusal> {
        let mut sealed = BTreeMap::new();
        let mut repeats = BTreeMap::new();
        let mut numbered = BTreeMap::new();
        for row in &rows {
            let _first = numbered.insert(row.sequence, (row.head, row.sealed.clone()));
            match row.sealed {
                Sealed::Act(transaction) => {
                    let _first = sealed.insert(transaction, SealedUnder { number: row.sequence, root: row.wall_root });
                }
                Sealed::Repeat(trigger) => {
                    let _first = repeats.insert(trigger, row.sequence);
                }
            }
        }
        Ok(Self { chain: Chain::of(wall, BlockRow::stored(rows)?), sealed, repeats, unreadable: Vec::new(), numbered })
    }

    /// The blocks as the seal's chain, which the transaction and repeat maps are not part of.
    pub(crate) fn into_chain(self) -> Chain {
        self.chain
    }

    /// The number of the block that seals `transaction`, when one does.
    pub(crate) fn sealing(&self, transaction: Uuid) -> Option<i64> {
        self.sealed.get(&transaction).map(|under| under.number)
    }

    /// The number of the block that seals the repeated refusal of `trigger`, when one does.
    pub(crate) fn repeat_sealing(&self, trigger: Uuid) -> Option<i64> {
        self.repeats.get(&trigger).copied()
    }

    /// The number of the block that seals `transaction` and the wall's root it was sealed under, when a block seals it.
    pub(super) fn sealed_under(&self, transaction: Uuid) -> Option<&SealedUnder> {
        self.sealed.get(&transaction)
    }
}

/// The block that seals a transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SealedUnder {
    /// The block's number.
    pub(super) number: i64,
    /// The wall's root the block holds.
    pub(super) root: [u8; 32],
}
