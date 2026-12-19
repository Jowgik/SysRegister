// expect: compiles
// Beside the wrong program: a unit's changes are made by their transaction, from the facts it states and the holdings its paths changed.
pub fn right<C: transaction::outcome::Cause>(
    unit: &record::start::Start,
    by: &transaction::Transaction<C>,
    facts: &[record::fact::Statement],
    holdings: &record::value::Holdings,
) -> Result<record::state::Changes, record::refusal::Refusal> {
    let by = by.header();
    record::state::Changes::of(unit, by.wall(), by.id(), &mut record::line::Lines::begin(), facts, holdings)
}
