// expect: E0599 no associated function or constant named `stored` found for struct `record::state::Changes<M>` in the current scope
// The rows the store holds of a version are read against the wall, the unit and the transaction the stored version names
// (`VersionRow::changes`): no caller names them (founder-rulings.md#atoms-and-units: "calls take the unit, never a bare id").
pub fn wrong(
    wall: base::id::Uuid,
    unit: base::id::Uuid,
    tx: base::id::Uuid,
    changes: Vec<record::state::Change>,
) -> Result<record::state::Changes, record::refusal::Refusal> {
    record::state::Changes::stored(wall, unit, tx, changes)
}
