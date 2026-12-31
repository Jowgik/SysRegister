//! A holding as it is stored.

use super::holding::Holding;
use super::sides::Sides;
use crate::line;
use crate::path::Nets;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::mark::{Lent, Read};
use std::marker::PhantomData;

/// A holding stored: the unit's holding in a measure after one transaction, with the net of the transaction's paths that
/// changed it. Made only inside the crate, by `Holdings::of` from the nets of a transaction's paths, so its balance is the one
/// rule 4 and rule 5 allow and no row exists that a path did not make.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldingRow<M = Lent> {
    wall: Uuid,
    unit: Uuid,
    tx: Uuid,
    line: i64,
    measure: Uuid,
    amount: i64,
    balance: i64,
    mark: PhantomData<M>,
}

impl HoldingRow<Read> {
    /// A holding row read back from the store, each number through its own parser.
    ///
    /// # Errors
    /// `LineBelowOne` when the line is below 1; `AmountOutOfRange` for the lowest i64, as the net or the balance.
    pub fn stored(wall: Uuid, unit: Uuid, tx: Uuid, line: i64, measure: Uuid, amount: i64, balance: i64) -> Result<Self, Refusal> {
        Ok(Self {
            wall,
            unit,
            tx,
            line: line::parse(line)?,
            measure,
            amount: base::amount::parse_minor(amount)?,
            balance: base::amount::parse_minor(balance)?,
            mark: PhantomData,
        })
    }
}

impl HoldingRow {
    /// The row for one net of `nets` on `unit`, made only by `Holdings::of`, its wall and its transaction the nets' own.
    /// Its measure and balance are the checked `holding`'s own, never stated beside it, so `holding()` gives back that holding whole.
    pub(super) const fn recorded(nets: &Nets, unit: Uuid, line: i64, amount: i64, holding: &Holding) -> Self {
        Self { wall: nets.wall(), unit, tx: nets.transaction(), line, measure: holding.measure, amount, balance: holding.balance, mark: PhantomData }
    }

}

impl<M> HoldingRow<M> {
    /// The row as the store holds it once written: a read row, never lent again.
    #[must_use]
    pub const fn kept(&self) -> HoldingRow<Read> {
        HoldingRow { wall: self.wall, unit: self.unit, tx: self.tx, line: self.line, measure: self.measure, amount: self.amount, balance: self.balance, mark: PhantomData }
    }

    /// The wall.
    #[must_use]
    pub const fn wall(&self) -> Uuid {
        self.wall
    }

    /// The unit that holds.
    #[must_use]
    pub const fn unit(&self) -> Uuid {
        self.unit
    }

    /// The transaction.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The line within the transaction.
    #[must_use]
    pub const fn line(&self) -> i64 {
        self.line
    }

    /// The measure.
    #[must_use]
    pub const fn measure(&self) -> Uuid {
        self.measure
    }

    /// The net of the transaction's paths in this measure.
    #[must_use]
    pub const fn amount(&self) -> i64 {
        self.amount
    }

    /// The balance after the transaction.
    #[must_use]
    pub const fn balance(&self) -> i64 {
        self.balance
    }

}

impl HoldingRow {
    /// The holding this row left, for the next transaction's `Holding::after`: the checked holding `Holdings::of` made the row from
    /// (`Holding::open` or `Holding::after`, under its unit's sides), its measure and balance taken from it alone (`recorded`). No other door reaches a lent row: its fields are private to this module, its
    /// one maker, `recorded`, is private and called by `Holdings::of` alone, and the store's read gives a `HoldingRow<Read>`
    /// (`stored`, `kept`), which has no `holding()` without its unit's sides.
    #[must_use]
    pub const fn holding(&self) -> Holding {
        Holding { measure: self.measure, balance: self.balance }
    }
}

impl HoldingRow<Read> {
    /// The holding a stored row left, held to its unit's `sides` by `Holding::open`, the one door of a holding read back.
    ///
    /// # Errors
    /// `HoldingBelowZero` or `HoldingAboveZero` (rule 4).
    pub fn holding(&self, sides: &Sides) -> Result<Holding, Refusal> {
        Holding::open(sides, self.measure, self.balance)
    }
}
