//! The moves of an act held to the ceilings.

use super::act_changes::Changes;
use super::asked::Asked;
use crate::ceiling::Within;
use crate::refusal::Refusal;
use crate::required::Required;
use base::fact::Facts;
use record::effect::Effect;
use record::path::{Move, Nets, Path};

/// The moves of an act whose counts passed the ceilings of one act: the first stage of `Changes`, made only by `Counted::of`,
/// which is the one place the counts are checked. A caller that has checks to make on the act's facts before it has the facts
/// (the engine admits them against the wall's declarations) makes this first, so the ceiling is refused before anything else.
#[derive(Debug, Clone)]
pub struct Counted {
    moves: Vec<Move>,
    within: Within,
}

impl Counted {
    /// The moves of an act whose transaction states `stated` facts and which asks `asked` beyond them, held to the ceilings.
    ///
    /// # Errors
    /// `FactsOverCeiling` when the facts past `usize`; `PathsOverCeiling`, `FactsOverCeiling`, `MembershipsOverCeiling` or
    /// `StartsOverCeiling` (`Within::of`, in that order).
    pub fn of(moves: Vec<Move>, stated: usize, asked: &Asked) -> Result<Self, Refusal> {
        let facts = stated.checked_add(asked.facts).ok_or(Refusal::FactsOverCeiling)?;
        let within = Within::of(moves.len(), facts, asked.memberships, asked.starts)?;
        Ok(Self { moves, within })
    }

    /// The changes of the act once its transaction's `facts` are in hand, `effect` being what the rest of the act does (its starts,
    /// declarations, keys, memberships, node and unit facts, kinds); the paths' own effect joins it, so no caller states less than
    /// the paths do.
    ///
    /// # Errors
    /// The record unit's `LineOverflow` and `AmountOverflow` from the paths; `ChangesNothing` when nothing the act does changes
    /// anything (rule 1).
    pub fn changes(self, facts: Facts, effect: Effect) -> Result<Changes, Refusal> {
        let Self { moves, within } = self;
        let paths = Path::lines(moves)?;
        effect.with(Nets::effect_of(&paths)?).required()?;
        Ok(Changes { paths, facts, within })
    }
}
