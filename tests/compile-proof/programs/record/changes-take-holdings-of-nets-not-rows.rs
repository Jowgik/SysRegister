// expect: E0308 mismatched types
// A unit's changes take the `Holdings` its transaction's paths made, whose only maker is `Nets`: the rows of holdings a caller
// holds are not those.
pub fn wrong(
    unit: &record::start::Start,
    wall: base::id::Uuid,
    tx: base::id::Uuid,
    facts: &[record::fact::Statement],
    holdings: &[record::value::HoldingRow],
) -> Result<record::state::Changes, record::refusal::Refusal> {
    record::state::Changes::of(unit, wall, tx, &mut record::line::Lines::begin(), facts, holdings)
}
