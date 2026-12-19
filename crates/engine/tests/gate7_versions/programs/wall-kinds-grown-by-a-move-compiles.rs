// expect: compiles
// Beside wall-kinds-made-by-its-fields.rs: the kinds of a wall grow by a move to a version a carried act holds.
pub fn right(kinds: &engine::kind_rules::kinds::WallKinds, carried: &engine::kind_rules::carried::Carried, wall: base::id::Uuid, tx: base::id::Uuid) -> Result<engine::kind_rules::kinds::WallKinds, engine::kind_rules::refusal::Rule> {
    let row = carried.row(wall, tx);
    kinds.moved(&row)
}
