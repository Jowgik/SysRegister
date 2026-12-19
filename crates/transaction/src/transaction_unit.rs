//! What a transaction is.

use crate::header::Header;
use crate::outcome::Cause;
use crate::refusal::Refusal;
use base::fact::Fact;
use base::mark::{Lent, Read};
use record::path::{Nets, Path};

/// A transaction: its header and its paths, with the leaf of both. It owns its paths: it numbers them from 1, balances
/// them per measure (rule 5) and finds what they change (rule 1); no other type holds those rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction<C, M = Lent> {
    pub(crate) header: Header<C, M>,
    pub(crate) paths: Vec<Path>,
    pub(crate) facts: Vec<Fact>,
}

impl<C: Cause, M> Transaction<C, M> {
    /// The transaction as the store holds it once written: read, never lent again.
    #[must_use]
    pub fn kept(&self) -> Transaction<C, Read> {
        Transaction { header: self.header.kept(), paths: self.paths.clone(), facts: self.facts.clone() }
    }

    /// The header.
    #[must_use]
    pub const fn header(&self) -> &Header<C, M> {
        &self.header
    }

    /// The paths, in line order; none for a refusal.
    #[must_use]
    pub fn paths(&self) -> &[Path] {
        &self.paths
    }

    /// What the paths come to for each unit in each measure: the only thing a holding changes by.
    ///
    /// # Errors
    /// The record unit's `AmountOverflow` when a unit's net in a measure does not fit 128 bits.
    pub fn nets(&self) -> Result<Nets, Refusal> {
        Ok(Nets::of(self.header.body.wall, self.header.body.id, &self.paths)?)
    }

    /// The facts, in attribute order.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    /// The leaf of the whole transaction: its hash.
    #[must_use]
    pub const fn leaf(&self) -> [u8; 32] {
        self.header.leaf
    }
}
