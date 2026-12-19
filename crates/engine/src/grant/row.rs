//! A grant node's row.

use crate::grant::scope::Clauses;
use action::operation::Operation;
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// A grant node's row: the node and the one operation it grants. A lent row (`Row<Lent>`), the only kind the store writes, is
/// made only by the engine for a node its request begins (`Row::of`, crate-private); every other caller reads one back
/// (`Row<Read>`), which the store never writes. The grant node is the engine's: no atom names a grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<M = Lent> {
    pub(super) wall: Uuid,
    pub(super) node: Uuid,
    pub(super) operation: Operation,
    pub(super) scope: Clauses,
    mark: PhantomData<M>,
}

impl Row {
    /// The grant node `node` of `wall`, granting `operation`: a lent row, made only inside the engine's grant path.
    #[must_use]
    pub(crate) const fn of(wall: Uuid, node: Uuid, operation: Operation, scope: Clauses) -> Self {
        Self { wall, node, operation, scope, mark: PhantomData }
    }

}

impl Row<Read> {
    /// A grant row read back from the store, its operation through its own table. A read row is never one an act lends.
    #[must_use]
    pub const fn stored(wall: Uuid, node: Uuid, operation: Operation, scope: Clauses) -> Self {
        Self { wall, node, operation, scope, mark: PhantomData }
    }
}

impl<M> Row<M> {
    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub fn kept(&self) -> Row<Read> {
        Row { wall: self.wall, node: self.node, operation: self.operation.clone(), scope: self.scope.clone(), mark: PhantomData }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The grant node.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The operation the node grants.
    #[must_use]
    pub fn operation(&self) -> Operation {
        self.operation.clone()
    }

    /// What the holder may do with the grant besides calling its operation.
    #[must_use]
    pub const fn scope(&self) -> &Clauses {
        &self.scope
    }
}
