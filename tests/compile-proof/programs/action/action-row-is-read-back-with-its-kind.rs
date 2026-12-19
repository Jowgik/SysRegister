// expect: E0308 mismatched types
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind": an action's row read back from the store is made of its
// own fields, the kind among them: the fields of a row cannot be given as bare ids.
pub fn wrong(wall: base::id::Uuid, leaf: [u8; 32]) -> Result<action::Row<base::mark::Read>, action::refusal::Refusal> {
    action::Row::stored(wall, leaf)
}
