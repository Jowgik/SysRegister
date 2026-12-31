//! What an act beyond its grant's scope is refused with: the codes and their words alone, so the cause that carries one names no grant.

use crate::words::{Said, Words};

/// Why an act is outside the scope of the grant it is decided under: one variant per clause, JG1380, JG1381 and JG1383 of its own,
/// and a holds clause's refusal passed up whole. JG1382, the holds clause's own code, which stood in for the operator's refusal, is
/// retired and never reused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ScopeRefusal {
    /// The act touches a unit of no kind, or of another kind than the grant's kind clause names.
    KindOutside,
    /// The act states a fact whose attribute the grant's fields clause does not name.
    FieldOutside,
    /// The grant's rule does not hold for a unit the act starts or changes: the operator's refusal of the relation, whole, passed up
    /// under the clause it limits (a rule that cannot be read of the unit is refused as the kinds carry it, `Clauses::judge`).
    HoldsNot(operators::refusal::Refusal),
    /// The act moves more of a measure than the grant's moves clause allows.
    MovesOver,
}

base::coded! {
    ScopeRefusal passes [HoldsNot = 1]
    KindOutside = base::Code::KindOutside,
    FieldOutside = base::Code::FieldOutside,
    MovesOver = base::Code::MovesOver,
}

impl ScopeRefusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::KindOutside => Said::Own(Words::new("The act touches a unit of no kind, or of another kind than the grant's kind clause names.", "Touch only units of the kind the grant allows.")),
            Self::FieldOutside => Said::Own(Words::new("The act states a fact whose attribute is not named by the grant's fields clause.", "State only attributes the grant allows, or ask for a wider grant.")),
            Self::HoldsNot(passed) => passed.words(),
            Self::MovesOver => Said::Own(Words::new("The act moves more of a measure than the grant's moves clause allows.", "Move at most the amount the grant allows in one act.")),
        }
    }
}
