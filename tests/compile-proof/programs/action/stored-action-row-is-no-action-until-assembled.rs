// expect: E0308 mismatched types
// A stored action is a row, not yet held to its leaf and its facts (audit P18, F3): a row read back is no action.
pub fn wrong(row: action::Row) -> action::Action {
    row
}
