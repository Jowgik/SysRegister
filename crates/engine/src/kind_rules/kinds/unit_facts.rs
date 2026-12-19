//! Says what a kind describes for the facts of its units.

use base::id::Uuid;

/// What a kind describes for the facts of its units (`Held::unit_facts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitFacts {
    /// Its units state facts of these attributes, in order.
    Described(Vec<Uuid>),
    /// Its units state no fact of their own, so every fact asked of one is refused by the kind.
    NoneOwn,
}
