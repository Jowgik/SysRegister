//! Reads the value a held kind version declares for its units.

use crate::kind_rules::kinds::held::Held;
use crate::kind_rules::kinds::held_state::HeldState;
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use unit::records::Valued;
use unit::refusal::Refusal as KindRefusal;

/// The value a held kind version declares for its units, in its own trait so a caller that reads no value does not take these methods.
pub trait HeldValue: HeldState {
    /// Whether a leg of value in `measure` may land on a unit of the kind: the kind declares the measure, a keyed read of the entity's
    /// own measures (`Entity::measured`), the one answer `judge::Declared::between` asks too. A kind that holds no value declares
    /// none, so every value move on its unit is refused by the unit crate's own refusal (glossary, Entity: "with none declared, every
    /// value move on it is refused"; founder-rulings.md, 2026-11-13: "a path in a measure its kind does not declare is refused").
    ///
    /// # Errors
    /// `LegsNotBalanced` for a value kind that does not declare the measure; `ValueNotDeclared` for a kind that holds no value.
    fn leg_in(&self, measure: Uuid) -> Result<(), Rule>;

    /// Whether a unit of the kind may hold `balance` in `measure`: the kind declares the measure (`leg_in`) and its two sides admit the
    /// balance, a negative one when it allows owing and a positive one when it allows holding. The one door of a balance against a kind,
    /// so a move reads what a unit holds through the kind and the judge holds no check of the kind's own.
    ///
    /// # Errors
    /// The refusal of `leg_in`, or the record unit's `HoldingBelowZero` or `HoldingAboveZero`.
    fn holds(&self, measure: Uuid, balance: i64) -> Result<(), Rule>;

    /// The measures the kind declares its units may hold value in, in order: an entity that declares value has them, every other kind
    /// declares none. The one place the measures of a kind are listed, so a move reads what a unit may hold from the kind it leaves.
    #[must_use]
    fn measures(&self) -> Vec<Uuid>;
}

impl HeldValue for Held {
    fn leg_in(&self, measure: Uuid) -> Result<(), Rule> {
        match self {
            Self::Entity(kind) if kind.body().measured(measure) => Ok(()),
            Self::Entity(kind) if matches!(kind.body().value(), Valued::Declared { .. }) => Err(Rule::Unit(KindRefusal::MeasureNotInKind)),
            Self::Entity(_) | Self::Agent(_) | Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => {
                Err(Rule::Unit(KindRefusal::ValueNotDeclared))
            }
        }
    }

    fn holds(&self, measure: Uuid, balance: i64) -> Result<(), Rule> {
        self.leg_in(measure)?;
        self.start_sides()?.admits(balance).map_err(Rule::from)
    }

    fn measures(&self) -> Vec<Uuid> {
        match self {
            Self::Entity(kind) => match kind.body().value() {
                Valued::Declared { measures, .. } => measures.iter().copied().collect(),
                Valued::Undeclared => Vec::new(),
            },
            Self::Agent(_) | Self::Membership(_) | Self::Operation(_) | Self::Transaction(_) | Self::Trigger(_) => Vec::new(),
        }
    }
}
