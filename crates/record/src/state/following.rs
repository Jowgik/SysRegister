//! The making of a unit's next version.

use super::changes::Changes;
use super::last::Last;
use super::version::Version;
use super::version_row::VersionRow;
use crate::refusal::Refusal;
use base::id::Uuid;

impl VersionRow {
    /// The version the transaction `tx` of `wall` makes of a unit at its time `time` (the ids and time of the transaction's own
    /// header, which the act holds), given the unit's last version as the engine read it and every change the transaction made
    /// to the unit.
    ///
    /// # Errors
    /// `RowForeign` when the changes are of another wall or transaction than `tx`; `VersionOfAnotherUnit` when the last
    /// version is another unit's or another wall's; `ClockWentBack` (the time unit's) when the transaction's time is before
    /// the last version's; `VersionOverflow`; the abstract unit's refusal of a leaf.
    pub fn following(last: &Last, changes: &Changes, wall: Uuid, tx: Uuid, time: i64) -> Result<Version, Refusal> {
        if wall != changes.wall || tx != changes.tx {
            return Err(Refusal::RowForeign);
        }
        let Self { wall: made_wall, unit, version, tx: made_tx, time, leaf, mark: _ } = last.made_after(changes, time)?;
        Ok(Version { wall: made_wall, unit, number: version, tx: made_tx, time, leaf })
    }

}
