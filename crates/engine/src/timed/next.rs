//! A unit's next due time under a scheduled kind.

use crate::kind_rules::act_plan::{Standing, Stated};
use crate::timed::fired::Fired;
use crate::timed::held::Timed;
use crate::timed::refusal::Refusal;
use crate::timed::schedule::next_due;
use base::id::Uuid;
use unit::triggers::Due;

/// A unit's next due time under a scheduled kind: at a time, or none, for a unit that states no time under the kind's attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// Due at this time.
    At(i64),
    /// Not due: the unit states no time, or none after the last.
    Undue,
}

impl Timed {
    /// The next due time of `unit` under `due` after the one last fired (`fired`): the next one on the kind's own schedule that is
    /// not before the version's declaration at `since`, or the time the unit states as its fact when it is after the last. `Undue`
    /// when the unit has no next due time: it states no time under the attribute, or none after the last.
    ///
    /// # Errors
    /// `DueBeyondRange` of `next_due`; `DueAttributeNotTime` for a due value that is no time.
    pub(super) fn due_of(due: &Due, since: i64, fired: Fired, standing: &impl Standing, unit: Uuid) -> Result<Next, Refusal> {
        match due {
            Due::Period { first, period } => next_due(*first, *period, since, fired).map(Next::At),
            Due::Fact { attribute } => {
                let at = match standing.fact(unit, *attribute) {
                    // A due attribute is declared a time when a wall moves to its kind (`due_holds`), and declared as no
                    // other type while the kind is in force (`Timed::admits`), so a value of another type is one the declarations
                    // never stood for: refused, never read as no due time. The value's one door to its time is base's
                    // `FactValue::time_or`, its variants being sealed to the base crate.
                    Stated::Holds(value) => value.time_or(Refusal::DueAttributeNotTime)?,
                    Stated::NeverStated | Stated::TakenBack => return Ok(Next::Undue),
                    // A sealed value the standing could not open names no due time.
                    Stated::Sealed(_unopened) => return Err(Refusal::DueAttributeNotTime),
                };
                Ok(match fired {
                    Fired::At(was) if at > was => Next::At(at),
                    Fired::At(_was) => Next::Undue,
                    Fired::Never => Next::At(at),
                })
            }
        }
    }
}
