// expect: E0308 mismatched types
// A start takes the `Sides` its unit declares, set once and never changed (rule 4); two flags of a caller's own are not those.
pub fn wrong(
    wall: base::id::Uuid,
    unit: base::id::Uuid,
    tx: base::id::Uuid,
    sides: (bool, bool),
    facts: &[record::fact::Statement],
    holdings: &record::value::Holdings,
) -> Result<record::start::Started, record::refusal::Refusal> {
    record::start::Start::begin(wall, tx, unit, sides, &mut record::line::Lines::begin(), facts, holdings)
}
