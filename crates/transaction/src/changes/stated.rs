//! The making of an act's changes from its moves.

use super::act_changes::Changes;
use super::asked::Asked;
use super::counted::Counted;
use crate::refusal::Refusal;
use base::fact::Facts;
use record::effect::Effect;
use record::path::Move;

impl Changes {
    /// The changes of an act that moves `moves` and whose transaction states `facts`, `effect` being what the rest of the act does
    /// and `asked` what it asks that this value does not hold. The counts are checked first (`Counted::of`), from `moves` and
    /// `facts` themselves, so no count disagrees with what is passed.
    ///
    /// # Errors
    /// `Counted::of`'s refusals, first; then `Counted::changes`'s.
    pub fn of(moves: Vec<Move>, facts: Facts, effect: Effect, asked: &Asked) -> Result<Self, Refusal> {
        let stated = match &facts {
            Facts::None => 0,
            Facts::These(_first, rest) => rest.len().checked_add(1).ok_or(Refusal::FactsOverCeiling)?,
        };
        Counted::of(moves, stated, asked)?.changes(facts, effect)
    }
}
