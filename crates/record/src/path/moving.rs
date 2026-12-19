//! What a caller asks to move.

use crate::refusal::Refusal;
use base::id::Uuid;

/// What a caller asks to move: a measure, an amount, the unit it leaves and the unit it reaches. The transaction numbers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub(super) measure: Uuid,
    pub(super) amount: i64,
    pub(super) from: Uuid,
    pub(super) to: Uuid,
}

impl Move {
    /// A move from its typed parts, its amount through the one parser of an amount, as `Path::stored` reads it back: no move
    /// holds an amount its stored row would be refused for. Closed: `declared` is the one door outside the crate.
    const fn new(measure: Uuid, amount: i64, from: Uuid, to: Uuid) -> Result<Self, Refusal> {
        match base::amount::parse_minor(amount) {
            Ok(amount) => Ok(Self { measure, amount, from, to }),
            Err(refused) => Err(Refusal::Unit(refused)),
        }
    }

    /// The move of `amount` in `measure` from the unit `from` to the unit `to`, each end the unit's own id: the one door of a
    /// move outside the crate, for the engine's typed leg (`Declared::moving`), an operation's path and a command read back.
    ///
    /// # Errors
    /// `AmountOutOfRange` (the abstract unit's) for the lowest i64, which has no negation.
    pub const fn declared(measure: Uuid, amount: i64, from: Uuid, to: Uuid) -> Result<Self, Refusal> {
        Self::new(measure, amount, from, to)
    }

    /// The measure the move is in.
    #[must_use]
    pub const fn measure(&self) -> Uuid {
        self.measure
    }

    /// The amount the move asks.
    #[must_use]
    pub const fn amount(&self) -> i64 {
        self.amount
    }

    /// The unit the move asks to take the amount from.
    #[must_use]
    pub const fn from(&self) -> Uuid {
        self.from
    }

    /// The unit the move asks to give the amount to.
    #[must_use]
    pub const fn to(&self) -> Uuid {
        self.to
    }
}
