//! An act node's row.

use super::used::Used;
use crate::operation::{Called, Level};
use ::node::Node;
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// An act node's row, written once with the act's other rows, by the act and nothing else. `C` is the cause a refused call of a
/// kind holds (`Called::Unheld`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<C, M = Lent> {
    wall: Uuid,
    node: Uuid,
    transaction: Uuid,
    called: Called<C>,
    level: Level,
    used: Used,
    mark: PhantomData<M>,
}

impl<C> Row<C> {
    /// The act node `node` begun by the transaction `tx`, calling `called` and entering by `level`: its wall and its id the node's
    /// own. Made by the act only.
    #[must_use]
    pub(crate) const fn of<F>(node: &Node<F>, tx: Uuid, called: Called<C>, level: Level, used: Used) -> Self {
        let header = node.header();
        Self { wall: header.wall(), node: header.id(), transaction: tx, called, level, used, mark: PhantomData }
    }
}

impl<C> Row<C, Read> {
    /// An act node's row read back from the store: what it called, the level and the grant used, each already read by its
    /// own table.
    #[must_use]
    pub const fn stored(wall: Uuid, node: Uuid, transaction: Uuid, called: Called<C>, level: Level, used: Used) -> Self {
        Self { wall, node, transaction, called, level, used, mark: PhantomData }
    }
}

impl<C: Clone, M> Row<C, M> {
    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The act's node.
    #[must_use]
    pub const fn node(&self) -> Uuid {
        self.node
    }

    /// The act's transaction.
    #[must_use]
    pub const fn transaction(&self) -> Uuid {
        self.transaction
    }

    /// What the act called.
    #[must_use]
    pub fn called(&self) -> Called<C> {
        self.called.clone()
    }

    /// The level the act entered by.
    #[must_use]
    pub fn level(&self) -> Level {
        self.level.clone()
    }

    /// The grant the act used.
    #[must_use]
    pub fn used(&self) -> Used {
        self.used.clone()
    }
}
