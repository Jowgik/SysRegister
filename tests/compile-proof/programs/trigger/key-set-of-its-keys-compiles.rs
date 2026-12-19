// expect: compiles
// Beside the wrong program: a key set is made by `KeySet::of` from the key rows alone, each key held under the id it holds.
pub fn right(wall: base::id::Uuid, row: trigger::key::KeyRow<base::mark::Read>) -> Result<trigger::key::KeySet, trigger::refusal::Refusal> {
    trigger::key::KeySet::of::<base::mark::Read>(wall, &[row], &[])
}
