// expect: E0061 this function takes 7 arguments but 6 arguments were supplied
// founder-rulings.md#atoms-and-units, 2026-11-17: "every unit must have a kind": an action's own fields, which its leaf is the formula
// of and which a row read back states, hold the kind and version it is realized under, so an action of no kind is not a program.
pub fn wrong(wall: base::id::Uuid, id: base::id::Uuid, trigger: base::id::Uuid, node: base::id::Uuid, time: i64, transaction: base::id::Uuid) -> action::Fields {
    action::Fields::new(wall, id, trigger, node, time, transaction)
}
