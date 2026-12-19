//! The sealing of one commit.

use super::chain_end::Tip;
use super::last::Last;
use crate::block::{Block, Entry, Previous};
use crate::refusal::Refusal;
use crate::sequence;
use crate::tree::Tree;
use crate::written::Written;
use std::collections::BTreeMap;

impl Tip {
    /// The block of the commit that wrote `written`, and the tip after it. The number is the last plus one, checked;
    /// the previous head is the last block's; the wall's root after the commit is the one given; each table's root is the Merkle root of the leaves written in it.
    ///
    /// # Errors
    /// `SequenceExhausted` when no number follows the last; the abstract unit's refusal from the hash.
    pub fn seal(&self, written: &Written, wall_root: [u8; 32]) -> Result<(Block, Self), Refusal> {
        let (sequence, previous) = match self.last {
            Last::Nothing => (sequence::FIRST, Previous::First),
            Last::Sealed { sequence, head } => (sequence::following(sequence)?, Previous::After(head)),
        };
        let entries = written
            .tables()
            .iter()
            .map(|(table, leaves)| Tree::root_of(leaves).and_then(|(size, root)| Entry::of(size, root)).map(|entry| (table.clone(), entry)))
            .collect::<Result<BTreeMap<_, _>, Refusal>>()?;
        let block = Block::made(self.wall, sequence, previous, wall_root, entries)?;
        let tip = Self { wall: self.wall, last: Last::Sealed { sequence, head: block.head() } };
        Ok((block, tip))
    }
}
