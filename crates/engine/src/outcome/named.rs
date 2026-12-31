//! What an answer of a refusal names.

use crate::cause::Cause;
use crate::kind_rules::ending::EndRefusal;
use crate::kind_rules::refusal::Rule as KindRule;
use crate::kind_rules::suggest::Suggestion;
use crate::refusal_units::RefusalUnitRow;

/// What an answer of a refusal names. A caller that says what blocks a move matches it whole, so a refusal whose units the record does not
/// hold is told as that and never as a refusal no unit blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named {
    /// The cause is of no unit of the wall as it stands: it names none.
    Nothing,
    /// Every unit and node that blocks the move, in the order of their ids, each with what it breaks and the change that brings it to the
    /// version moved to.
    Units(Vec<Suggestion>),
    /// The refusal is of a move that units block, and the record holds none of them: it was recorded before its units were, or it is a
    /// repeat's row, which holds none.
    Unrecorded,
}

impl Named {
    /// Whether a refusal by `cause` names the units and nodes that block it: a move to a version that units break (JG1259), or an act on a
    /// retired kind (JG1297), which names each with its kind and the day the kind retired. The one home of that question, for the writer
    /// that finds them and the record that gives them back.
    #[must_use]
    pub(crate) fn asked_of(cause: &Cause) -> bool {
        *cause == Cause::Kind(KindRule::MoveBreaksUnit) || *cause == Cause::Ended(EndRefusal::KindRetired)
    }

    /// What a refusal by `cause` names when `suggestions` are what is held of it.
    #[must_use]
    pub(crate) fn of(cause: &Cause, suggestions: Vec<Suggestion>) -> Self {
        match (Self::asked_of(cause), suggestions.is_empty()) {
            (true | false, false) => Self::Units(suggestions),
            (true, true) => Self::Unrecorded,
            (false, true) => Self::Nothing,
        }
    }

    /// What a refusal by `cause` names as its record holds it: its stored units, in the order of their lines, whatever order the store
    /// gave them.
    #[must_use]
    pub(crate) fn recorded<M>(cause: &Cause, units: &[RefusalUnitRow<M>]) -> Self {
        let mut lined: Vec<&RefusalUnitRow<M>> = units.iter().collect();
        lined.sort_by_key(|row| row.line());
        Self::of(cause, lined.into_iter().map(|row| row.suggestion().clone()).collect())
    }

    /// The suggestions named, none where none is held: a caller that must tell the two apart matches the case.
    #[must_use]
    pub fn suggestions(&self) -> &[Suggestion] {
        match self {
            Self::Units(suggestions) => suggestions,
            Self::Nothing | Self::Unrecorded => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kind_rules::suggest::Breaks;
    use base::mark::Read;
    use support::failure::{Failure, same};

    /// A refused move with no unit row, as every engine before the rows left it, is told apart from a refusal that names none.
    #[test]
    fn a_refused_move_with_no_unit_row_is_unrecorded_and_another_refusal_names_nothing() -> Result<(), Failure> {
        let none: [RefusalUnitRow<Read>; 0] = [];
        let moved = Cause::Kind(KindRule::MoveBreaksUnit);
        same("a refused move with no unit row", &Named::recorded(&moved, &none), &Named::Unrecorded)?;
        same("a refusal of another cause with no unit row", &Named::recorded(&Cause::Kind(KindRule::UnitWithoutKind), &none), &Named::Nothing)?;
        let blocking = vec![Suggestion::of(base::id::issue(), Breaks::PairRepeated)];
        same("a refused move with its unit", &Named::of(&moved, blocking.clone()), &Named::Units(blocking))
    }
}
