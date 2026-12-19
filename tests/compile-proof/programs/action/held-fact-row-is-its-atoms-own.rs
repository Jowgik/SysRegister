// expect: E0308 mismatched types
// The trigger's, the action's and the transaction's fact rows are one definition, `HeldRow`, and stay three types: a
// trigger's fact row is never an action's.
pub fn wrong(row: trigger::fact::Row) -> action::fact::Row { row }
