//! The walk of a chain in the order stored.

use super::chain::Chain;
use super::finding::Finding;
use super::walked::Walked;
use crate::block::Previous;
use crate::publish::Publication;
use crate::refusal::Refusal;
use crate::sequence;
use crate::tip::Last;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

impl Chain {
    fn flag<R>(changed: &mut BTreeSet<i64>, findings: &mut Vec<Finding<R>>, sequence: i64) {
        if changed.insert(sequence) {
            findings.push(Finding::BlockChanged { sequence });
        }
    }

    /// The chain walked in the order stored.
    pub(super) fn walk<R>(&self, publication: &Publication) -> Result<Walked<R>, Refusal> {
        if let Publication::Latest(head) = publication
            && head.wall() != self.wall
        {
            return Err(Refusal::OfAnotherWall);
        }
        let mut findings = Vec::new();
        let mut changed = BTreeSet::new();
        let mut expected = sequence::FIRST;
        let mut prior = Last::Nothing;
        for block in &self.blocks {
            let sequence = block.sequence();
            if sequence < expected {
                Self::flag(&mut changed, &mut findings, sequence);
                continue;
            }
            let linked = match prior {
                Last::Nothing => Previous::First,
                Last::Sealed { head, .. } => Previous::After(head),
            };
            if sequence > expected {
                let to = sequence::preceding(sequence)?;
                findings.push(if block.previous() == linked {
                    Finding::SequenceGap { from: expected, to }
                } else {
                    Finding::BlockRemoved { from: expected, to }
                });
            }
            if block.wall() != self.wall || block.recomputed()? != block.head() {
                Self::flag(&mut changed, &mut findings, sequence);
            } else if sequence == expected && block.previous() != linked {
                match prior {
                    Last::Sealed { sequence: before, .. } => Self::flag(&mut changed, &mut findings, before),
                    Last::Nothing => Self::flag(&mut changed, &mut findings, sequence),
                }
            }
            prior = Last::Sealed { sequence, head: block.head() };
            expected = sequence::following(sequence)?;
        }
        let last = prior;
        if let Publication::Latest(head) = publication {
            let mut heads: BTreeMap<i64, BTreeSet<[u8; 32]>> = BTreeMap::new();
            for block in &self.blocks {
                let stored = match heads.entry(block.sequence()) {
                    Entry::Occupied(held) => held.into_mut(),
                    Entry::Vacant(first) => first.insert(BTreeSet::new()),
                };
                let _new = stored.insert(block.head());
            }
            let held = heads.get(&head.sequence());
            let numbered = held.is_some();
            let agreed = held.is_some_and(|stored| stored.contains(&head.head()));
            if !numbered {
                match last {
                    Last::Nothing => findings.push(Finding::TailRemoved { from: sequence::FIRST, to: head.sequence() }),
                    Last::Sealed { sequence: top, .. } if head.sequence() > top => {
                        findings.push(Finding::TailRemoved { from: sequence::following(top)?, to: head.sequence() });
                    }
                    // The published number lies below the last stored block and no block has it: the walk already named
                    // the numbers missing there as removed or a gap.
                    Last::Sealed { .. } => {}
                }
            } else if !agreed {
                Self::flag(&mut changed, &mut findings, head.sequence());
            }
        }
        Ok(Walked { findings, changed, last })
    }
}
