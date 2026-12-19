//! A fact of a node version as it is stored.

use crate::refusal::Refusal;
use base::fact::Fact;
use base::id::Uuid;
use base::mark::{Lent, Read};
use record::fact::Stance;
use record::version;
use std::marker::PhantomData;

/// One fact a version of a node asserts or takes back, as a row: the fact as the store holds it. Made only from a `State`,
/// or read back from the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactRow<M = Lent> {
    pub(crate) wall: Uuid,
    pub(crate) node: Uuid,
    pub(crate) version: i64,
    pub(crate) tx: Uuid,
    pub(crate) fact: Fact,
    pub(crate) stance: Stance,
    pub(crate) mark: PhantomData<M>,
}

impl FactRow<Read> {
    /// A fact of a node version read back from the store: the fact already through `Fact::stored`, the version through its
    /// own parser.
    ///
    /// # Errors
    /// The version's refusal when the number is below 1.
    pub fn stored(wall: Uuid, node: Uuid, version: i64, tx: Uuid, fact: Fact, stance: Stance) -> Result<Self, Refusal> {
        Ok(Self { wall, node, version: version::parse(version)?, tx, fact, stance, mark: PhantomData })
    }
}

impl<M> FactRow<M> {
    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> FactRow<Read> {
        FactRow { wall: self.wall, node: self.node, version: self.version, tx: self.tx, fact: self.fact.clone(), stance: self.stance.clone(), mark: PhantomData }
    }

    /// The transaction that wrote the version stating it: the key the seal covers it by, as a unit's fact.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The fact.
    #[must_use]
    pub const fn fact(&self) -> &Fact {
        &self.fact
    }

    /// Whether the version asserts the fact or takes it back.
    #[must_use]
    pub fn stance(&self) -> Stance {
        self.stance.clone()
    }

    /// The node the fact belongs to.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The version that states it.
    #[must_use]
    pub const fn version(&self) -> i64 {
        self.version
    }
}
