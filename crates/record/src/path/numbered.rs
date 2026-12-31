//! One numbered path of a transaction.

use super::moving::Move;
use crate::line;
use crate::refusal::Refusal;
use base::id::Uuid;
use base::leaf::Field;

/// One path of a transaction: a line, a measure, an amount, the unit it leaves and the unit it reaches. It belongs to the
/// transaction that holds it, which numbers and balances every path it holds; a path states no wall and no transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    line: i64,
    measure: Uuid,
    amount: i64,
    from: Uuid,
    to: Uuid,
}

impl Path {
    /// A path of a transaction: numbered by `lines`, never by a caller.
    const fn numbered(line: i64, each: &Move) -> Self {
        Self { line, measure: each.measure, amount: each.amount, from: each.from, to: each.to }
    }

    /// What a caller asked to move, numbered from 1 in the order given: the paths of a new transaction. A path lowers the
    /// holding of the unit it leaves and raises the holding of the unit it reaches by one amount, so each measure's holdings
    /// change by amounts that sum to zero by construction (rule 5, design.md section 5): there is no path that does not
    /// balance, and a single path from one unit to another is a transfer. An act, which holds paths before its
    /// transaction is made, makes its paths here too.
    ///
    /// # Errors
    /// `LineOverflow`.
    pub fn lines(moves: Vec<Move>) -> Result<Vec<Self>, Refusal> {
        let mut paths = Vec::with_capacity(moves.len());
        let mut line = line::FIRST;
        for each in moves {
            paths.push(Self::numbered(line, &each));
            line = line::next(line)?;
        }
        Ok(paths)
    }

    /// A path read back from the store, its line and its amount through their own parsers.
    ///
    /// # Errors
    /// `LineBelowOne`; `AmountOutOfRange` for the lowest i64.
    pub fn stored(line: i64, measure: Uuid, amount: i64, from: Uuid, to: Uuid) -> Result<Self, Refusal> {
        Ok(Self { line: line::parse(line)?, measure, amount: base::amount::parse_minor(amount)?, from, to })
    }

    /// The path's line.
    #[must_use]
    pub const fn line(&self) -> i64 {
        self.line
    }

    /// The measure.
    #[must_use]
    pub const fn measure(&self) -> Uuid {
        self.measure
    }

    /// The amount.
    #[must_use]
    pub const fn amount(&self) -> i64 {
        self.amount
    }

    /// The unit the amount leaves.
    #[must_use]
    pub const fn from(&self) -> Uuid {
        self.from
    }

    /// The unit the amount reaches.
    #[must_use]
    pub const fn to(&self) -> Uuid {
        self.to
    }

    /// The path as the fields of its transaction's leaf, in a fixed order.
    #[must_use]
    pub fn fields(&self) -> [Field<'_>; 5] {
        [
            Field::Int(self.line),
            Field::Id(self.measure),
            Field::Int(self.amount),
            Field::Id(self.from),
            Field::Id(self.to),
        ]
    }
}
