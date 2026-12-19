// expect: E0425 cannot find type `Movement` in module `record::value`
// There is no line of value: no type holds an amount in a measure that a unit's holding could be changed by. A holding changes
// by a path of a transaction (design.md, section 5).
pub fn wrong(line: record::value::Movement) -> record::value::Movement { line }
