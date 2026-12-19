// expect: E0599 no associated function or constant named `state` found for struct `FactRow<M>` in the current scope
// A fact row is made only by a start or by the changes of a unit, which name its wall, unit and transaction once: there is no public constructor from raw parts.
pub fn wrong() -> record::fact::FactRow { record::fact::FactRow::state(loop {}, loop {}, loop {}, loop {}, loop {}) }
