//! A transaction's facts (founder-rulings.md#atoms-and-units, 2026-11-12: "state and facts are also required."; "no, fix
//! it. everything must be typed sealed and hased."): an attribute and a value of one of the six fact types, each made only
//! by the engine's wall writer after it checked the fact against its declaration (`base::fact::Fact`). A fact is part of
//! the transaction's
//! leaf and a row of the transaction facts table. The row, the table's shape and its reading are written once, by
//! `base::held!`; this file names the table.

use base::fact::Fact;
use base::held;
use base::id::Uuid;

/// A fact as the transaction facts table holds it: the wall and the transaction it belongs to, and the fact. Made only by its transaction
/// (`Transaction::fact_rows`) or read back from the store; what it does is written once, by `held!`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row<'a, M = base::mark::Lent> {
    wall: Uuid,
    holder: Uuid,
    fact: std::borrow::Cow<'a, Fact>,
    mark: std::marker::PhantomData<M>,
}

held!(Row, transaction);
