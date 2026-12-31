//! How many members stand under each kind, in each state.

use super::filter::Filter;
use crate::refusal::Refusal;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

/// How many members stand under each kind, in each state (ADR 0020, decision 5): what a count over a node's members reads, in place
/// of every member. It is changed one member at a time, by `join` and `leave`, each in checked arithmetic, and a kind and state no
/// member stands under is not held, so two counts of the same members are equal however they were reached. The nodes a member is in
/// are counted by the same type, by the node's kind and state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headcount {
    /// Every member counted, whatever its kind and state.
    total: usize,
    /// The members of each kind and state, none of them 0.
    held: BTreeMap<(String, String), usize>,
}

impl Headcount {
    /// No member counted.
    #[must_use]
    pub const fn none() -> Self {
        Self { total: 0, held: BTreeMap::new() }
    }

    /// One more member of the kind `kind` in the state `state`.
    ///
    /// # Errors
    /// `CountOverflows` for a count past the range of its integer; the count is then as it was.
    pub fn join(&mut self, kind: &str, state: &str) -> Result<(), Refusal> {
        let total = self.total.checked_add(1).ok_or(Refusal::CountOverflows)?;
        match self.held.entry((kind.to_owned(), state.to_owned())) {
            Entry::Vacant(first) => {
                let _one = first.insert(1);
            }
            Entry::Occupied(mut held) => {
                let more = held.get().checked_add(1).ok_or(Refusal::CountOverflows)?;
                let _fewer = held.insert(more);
            }
        }
        self.total = total;
        Ok(())
    }

    /// One member fewer of the kind `kind` in the state `state`.
    ///
    /// # Errors
    /// `CountOverflows` when no such member is counted: a count is never below zero, and never held at zero in its place. The count is
    /// then as it was.
    pub fn leave(&mut self, kind: &str, state: &str) -> Result<(), Refusal> {
        let total = self.total.checked_sub(1).ok_or(Refusal::CountOverflows)?;
        match self.held.entry((kind.to_owned(), state.to_owned())) {
            Entry::Vacant(_none) => return Err(Refusal::CountOverflows),
            Entry::Occupied(mut held) => {
                let fewer = held.get().checked_sub(1).ok_or(Refusal::CountOverflows)?;
                if fewer == 0 {
                    let _last = held.remove();
                } else {
                    let _more = held.insert(fewer);
                }
            }
        }
        self.total = total;
        Ok(())
    }

    /// Every member counted, whatever its kind and state.
    #[must_use]
    pub const fn total(&self) -> usize {
        self.total
    }

    /// Each kind and state a member stands under, with how many do, in the order of the names.
    pub fn each(&self) -> impl Iterator<Item = (&str, &str, usize)> {
        self.held.iter().map(|((kind, state), count)| (kind.as_str(), state.as_str(), *count))
    }

    /// The members of the kind named `kind` alone, counted by state.
    ///
    /// # Errors
    /// `CountOverflows` for a count past the range of its integer.
    pub fn of_kind(&self, kind: &str) -> Result<Self, Refusal> {
        let total = self.summed(|named, _state| named == kind)?;
        let held = self.held.iter().filter(|((named, _state), _count)| named == kind).map(|(under, count)| (under.clone(), *count)).collect();
        Ok(Self { total, held })
    }

    /// How many members stand in the state `state`, whatever their kind.
    ///
    /// # Errors
    /// `CountOverflows` for a count past the range of its integer.
    pub fn in_state(&self, state: &str) -> Result<usize, Refusal> {
        self.summed(|_kind, held| held == state)
    }

    /// How many members `filter` takes: the counts of the kinds and states it takes, summed.
    ///
    /// # Errors
    /// `CountOverflows` for a count past the range of its integer.
    pub fn taken(&self, filter: &Filter) -> Result<usize, Refusal> {
        self.summed(|kind, state| filter.takes_of(kind, state))
    }

    /// The counts of the kinds and states `takes` takes, summed in checked arithmetic.
    fn summed(&self, takes: impl Fn(&str, &str) -> bool) -> Result<usize, Refusal> {
        self.each().filter(|&(kind, state, _count)| takes(kind, state)).try_fold(0_usize, |sum, (_kind, _state, count)| sum.checked_add(count)).ok_or(Refusal::CountOverflows)
    }
}
