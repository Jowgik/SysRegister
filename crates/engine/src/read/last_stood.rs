//! Finds the last version that stood at an instant.

/// The last version of one unit's chain that stood at `instant`: the visible version with the highest number, or none when
/// every version was written after it. A chain's times never go back (`base::time::Last::admit`), so the versions whose act
/// time is at or before `instant` are exactly the prefix the chain had made by then; the rows of that version's transaction
/// are the unit's state at that instant. This is how an as-of read over a table that carries no act time of its own (a
/// unit's start, facts and holdings) is answered, kept in Rust so the statement keeps no join and no subquery.
#[must_use]
pub fn last_stood<'a>(
    versions: impl IntoIterator<Item = &'a record::state::VersionRow<base::mark::Read>>,
    instant: i64,
) -> Option<&'a record::state::VersionRow<base::mark::Read>> {
    versions.into_iter().filter(|row| row.time() <= instant).max_by_key(|row| row.version())
}

#[cfg(test)]
mod tests {
    use super::last_stood;
    use base::id::{self, Uuid};
    use base::mark::Read as ReadMark;
    use record::state::VersionRow;

    fn version(unit: Uuid, number: i64, at: i64) -> Result<VersionRow<ReadMark>, String> {
        VersionRow::stored(id::issue(), unit, number, id::issue(), at, [0_u8; 32]).map_err(|refusal| format!("a version refused: {refusal:?}"))
    }

    #[test]
    fn correct_a_version_written_after_the_instant_is_invisible_and_none_is_read_before_its_own_time() -> Result<(), String> {
        let unit = id::issue();
        let rows = [version(unit, 1, 100)?, version(unit, 2, 200)?, version(unit, 3, 300)?];
        let at_two = last_stood(&rows, 200).map(VersionRow::version);
        if at_two != Some(2) {
            return Err(format!("as of 200 want the version written at 200, version 2, got {at_two:?}"));
        }
        let at_one = last_stood(&rows, 100).map(VersionRow::version);
        if at_one != Some(1) {
            return Err(format!("as of 100 want version 1 and not the later ones, got {at_one:?}"));
        }
        let at_three = last_stood(&rows, 300).map(VersionRow::version);
        if at_three != Some(3) {
            return Err(format!("as of 300 want version 3, got {at_three:?}"));
        }
        if last_stood(&rows, 99).is_some() {
            return Err(String::from("a version was read before its own time"));
        }
        Ok(())
    }
}
