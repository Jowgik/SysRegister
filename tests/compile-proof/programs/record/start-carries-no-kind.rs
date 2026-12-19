// expect: E0599 no method named `kind` found
// A start carries no kind (founder-rulings.md#fact-and-unit, "no kinds in the core units."): the record unit has none to name.
pub fn wrong(start: &record::start::Start) { let _ = start.kind(); }
