// expect: E0308 mismatched types
// A version follows the last version the engine read of its unit's chain (`Last`), never a version number of a caller's own.
pub fn wrong(
    last: i64,
    changes: &record::state::Changes,
    wall: base::id::Uuid,
    tx: base::id::Uuid,
    time: i64,
) -> Result<record::state::Version, record::refusal::Refusal> {
    record::state::VersionRow::following(last, changes, wall, tx, time)
}
