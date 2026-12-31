//! The atom a member realizes.

use crate::refusal::Refusal;

/// The atom a member realizes: the one list of the five, with the number a leaf holds for each.
#[derive(Debug, Clone,PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Atom {
    /// A record unit.
    Record,
    /// A trigger unit.
    Trigger,
    /// An action unit.
    Action,
    /// A transaction unit.
    Transaction,
    /// A node unit.
    Node,
}

base::numbered!(Atom, number, Refusal::AtomUnknown | SentAtomUnknown, Record = 1, Trigger = 2, Action = 3, Transaction = 4, Node = 5);

impl Atom {
    /// Every atom once, in the order of its number: read from the one numbering (`from_number`) from 1 until a number names no
    /// atom, so no list of the atoms is stored beside it and no successor chain is written (ban 19).
    pub fn each() -> impl Iterator<Item = Self> {
        (1_i64..).map(Self::from_number).take_while(Result::is_ok).flatten()
    }
}
