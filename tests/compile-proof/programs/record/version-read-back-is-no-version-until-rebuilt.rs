// expect: E0308 `?` operator has incompatible types
// Adversarial (2026-11-14): a version read back from the store is no version of its chain until it is rebuilt: a stored row
// with a leaf no formula made cannot stand as the last version a new one follows.
pub fn wrong(wall: base::id::Uuid, unit: base::id::Uuid, tx: base::id::Uuid) -> Result<record::state::Last, record::refusal::Refusal> {
    Ok(record::state::Last::Was(record::state::VersionRow::stored(wall, unit, 7, tx, 0, [0; 32])?))
}
