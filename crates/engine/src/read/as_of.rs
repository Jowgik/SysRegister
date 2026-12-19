//! Holds a read of versions to an instant.

use super::chosen::Chosen;
use super::last_stood::last_stood;
use super::state::State;
use super::table::Read;
use super::written::Written;
use crate::grant::ReadScope;
use crate::refusal::Refusal;
use crate::walls::Walls;
use crate::writer::Writer;
use base::id::Uuid;
use record::refusal::Refusal as RecordRefusal;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use store::stored::Cell;

/// What stood of a unit at a system time (`Walls::as_of`): the last version made at or before it with the state that version's chain
/// rebuilds, or no version made by then.
#[derive(Debug, Clone)]
pub enum AsOf {
    /// The last version made at or before the instant, and the unit's state at it, held to the reader's grant.
    Stood {
        /// The version.
        version: record::state::VersionRow<base::mark::Read>,
        /// The state at the version.
        state: State,
    },
    /// No version of the unit was made at or before the instant.
    Absent,
}

impl Walls {
    /// The state of `unit` in the wall `by` serves as it stood at the system time `instant`, for the reader whose read grant is
    /// `scope`: the last version whose act's time is at or before the instant (`Read::as_of`, `last_stood`), and the state its chain's
    /// prefix rebuilds (`State::rebuilt`), held to the grant (`State::within`).
    ///
    /// # Errors
    /// The node unit's `NotGranted` when the read grant does not reach the unit; `UnitUnknown` when the wall holds no such unit; the
    /// refusals of `State::rebuilt`; the abstract unit's `TimeBeforeEpoch` for an instant before 1970; the database's refusal and the
    /// refusal of a row whose tag fails.
    pub async fn as_of(&self, by: &Writer, scope: &ReadScope, unit: Uuid, instant: i64) -> Result<AsOf, Refusal> {
        if !scope.reaches(unit) {
            return Err(Refusal::Node(node::refusal::Refusal::NotGranted));
        }
        let started: Vec<record::start::Start<base::mark::Read>> =
            self.select(by, &Read::<record::start::Start<base::mark::Read>>::of()?.equals(StartColumn::Unit, Cell::Id(unit))).await?;
        if started.is_empty() {
            return Err(Refusal::Record(RecordRefusal::UnitUnknown));
        }
        let versions: Vec<record::state::VersionRow<base::mark::Read>> =
            self.select(by, &Read::<record::state::VersionRow<base::mark::Read>>::of()?.equals(VersionColumn::Unit, Cell::Id(unit)).as_of(instant)?).await?;
        let Some(stood) = last_stood(&versions, instant) else { return Ok(AsOf::Absent) };
        let Written { facts, holdings } = self.rows_of(by, unit, &versions).await?;
        let chosen = Chosen { version: stood, date: stood.time(), at: instant };
        let state = State::rebuilt(&chosen, &versions, &facts, &holdings)?.within(scope, unit);
        Ok(AsOf::Stood { version: stood.clone(), state })
    }
}

impl Read<record::state::VersionRow<base::mark::Read>> {
    /// The unit versions whose act's system time is at or before `instant`: the rows a reader sees stood at that instant, and
    /// none written after it. A read with no as-of bound reads every version.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `instant` is before 1970.
    pub fn as_of(self, instant: i64) -> Result<Self, Refusal> {
        self.at_most(store::record::state::VersionColumn::Time, instant)
    }
}

impl Read<node::VersionRow<base::mark::Read>> {
    /// The node versions whose act's system time is at or before `instant`, as `as_of` gives a unit's versions.
    ///
    /// # Errors
    /// The abstract unit's `TimeBeforeEpoch` when `instant` is before 1970.
    pub fn as_of(self, instant: i64) -> Result<Self, Refusal> {
        self.at_most(store::node::VersionColumn::Time, instant)
    }
}

#[cfg(test)]
mod tests {
    use super::Read;
    use base::mark::Read as ReadMark;
    use record::state::VersionRow;
    use sea_query::PostgresQueryBuilder;

    #[test]
    fn correct_the_as_of_filter_holds_a_version_at_or_before_the_instant_and_a_plain_read_holds_none() -> Result<(), String> {
        let plain = Read::<VersionRow<ReadMark>>::of().map_err(|refusal| format!("a read refused: {refusal:?}"))?;
        let (unbounded, _values) = plain.rows().build(PostgresQueryBuilder);
        if unbounded.contains("<=") {
            return Err(format!("a read with no as-of holds a time bound: {unbounded}"));
        }
        let bounded = Read::<VersionRow<ReadMark>>::of()
            .map_err(|refusal| format!("a read refused: {refusal:?}"))?
            .as_of(200)
            .map_err(|refusal| format!("an as-of refused: {refusal:?}"))?;
        let (sql, _values) = bounded.rows().build(PostgresQueryBuilder);
        if !sql.contains("\"at\" <= $1") {
            return Err(format!("the as-of select holds no time bound at or before the instant: {sql}"));
        }
        Ok(())
    }
}
