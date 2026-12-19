// expect: E0599 no associated function or constant named `record` found for struct `HoldingRow<M>` in the current scope
// A line of value is made only by a start or by the changes of a unit, which hold its sides: there is no public constructor from raw parts.
pub fn wrong() -> record::value::HoldingRow { record::value::HoldingRow::record(loop {}, loop {}, loop {}, loop {}, loop {}) }
