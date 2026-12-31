//! Puts an act's rows in the batch's sheet.

use super::applying::Applying;
use super::decided::Decided;
use crate::declaration::fact::CheckedFact;
use crate::grant::Row as GrantRow;
use crate::refusal::Refusal;
use crate::sealing::Commit;
use crate::sheet::Sheet;
use action::act::Act;
use store::stored::Sink;

impl Applying {
    /// The act's rows: the act begins its own node (founder-rulings.md#transaction, answer 2), holding the trigger, its action
    /// and its transaction, written once, here, with the act's transaction and the record rows of an applied plan. The act
    /// made the trigger from the proven claim and its transaction, which the trigger's leaf holds. Every unit the act started
    /// or changed meets at the act's node (founder-rulings.md#the-test, 2026-11-07: "if a core unit do value/fact change
    /// without node and transaction - not connected"). The rows are written in the order the tables refer to one another, and
    /// the commit of them is returned.
    pub(super) fn open(sheet: &mut Sheet, act: &Act<crate::cause::Cause, CheckedFact>, grants: &[GrantRow], decided: &Decided) -> Result<Commit, Refusal> {
        // The act's write set (store::action::act::head_into and tail_into), around its record rows: each row is put by its own type, so
        // its tag and its leaf for the seal are made from the cells the row states, and the database is sent one insert for each
        // table, not one for each row.
        store::action::act::head_into(act, sheet, |sheet| grants.iter().try_for_each(|grant| sheet.put(grant)))?;
        match decided {
            Decided::Applied(granted, _stated, _decision, _carried, _timed, _erasing) => granted.rows().put_into(sheet)?,
            // A refused transaction starts, changes and declares nothing: its rows are the act's alone.
            Decided::Refused(_transaction, _decision) => {}
        }
        store::action::act::tail_into(act, sheet)?;
        Self::commit_of(act, decided.versions())
    }
}
