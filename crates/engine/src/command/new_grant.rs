//! A grant a command creates after founding.

use crate::grant::Clauses;
use action::operation::Operation;
use node::link::Held;

/// A grant to create after founding (founder-rulings.md, the 2026-11-29 line, his "yes to three" to "May an act create a grant
/// after founding, and who may call it"; ADR 0009): the operation its node grants, its holders, and its scope, the clauses a grant
/// of any operation carries (ADR 0009: "Read rights are grants of the same shape naming a read"). A read grant's scope is what it
/// opens and how far it reaches (`grant::ReadGrant::scoped`), stored on its grant node as every grant's scope is.
#[derive(Debug, Clone)]
pub struct NewGrant {
    pub(super) operation: Operation,
    pub(super) first: node::member::Member,
    pub(super) others: Vec<node::member::Member>,
    pub(super) scope: Clauses,
}

impl NewGrant {
    /// A grant of `operation` held by `first`, within no clause.
    #[must_use]
    pub fn new(operation: Operation, first: &impl Held) -> Self {
        Self { operation, first: first.member(), others: Vec::new(), scope: Clauses::open() }
    }
}
