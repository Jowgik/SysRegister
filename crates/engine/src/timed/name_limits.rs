//! The limits a trigger kind's name is held to.

use crate::command::initiated::Initiated;
use crate::refusal::Refusal as EngineRefusal;
use crate::timed::refusal::Refusal;
use crate::timed::statement::KindStatement;
use base::blank;
use base::id::Uuid;
use base::text;
use trigger::claim::CUSTOM_LONGEST;
use trigger::source::By;

impl KindStatement {
    /// The name of a trigger kind: the one check of a name (`base::text::named`), then the trigger kind's own two limits, which
    /// that check does not hold: a name that shows a character, and one whose every cause's custom key the claim holds
    /// (`trigger::claim::CUSTOM_LONGEST`, the one owner of the limit). The longest key a cause makes is the key's own layout
    /// (`Initiated::key`) under the highest version (`i64::MAX`, a version being at least one) and the longest cause, an act's id
    /// and a unit's id (`By::ActOn`, each id of one length), so a kind declared is never refused at a firing for its key.
    pub(super) fn named(name: &str) -> Result<String, EngineRefusal> {
        let held = text::named(name)?;
        Self::name_fits(&held)?;
        Ok(held)
    }

    /// The trigger kind's own two limits of a name `named` has held to the one check of a name: the one place they are held, for a
    /// kind an act declares (`named`) and for a version a wall moves to (`Timed::moved_under`), whose name the unit crate's check of a
    /// name held (`unit::shelf::Version`).
    ///
    /// # Errors
    /// `KindNameBlank`; `KindNameTooLong`.
    pub(super) fn name_fits(name: &str) -> Result<(), Refusal> {
        if blank::is_blank(name) {
            return Err(Refusal::KindNameBlank);
        }
        let longest_key = Initiated::key(name, i64::MAX, &By::ActOn { act: Uuid::nil(), unit: Uuid::nil() });
        if longest_key.len() > usize::from(CUSTOM_LONGEST) {
            return Err(Refusal::KindNameTooLong);
        }
        Ok(())
    }
}
