// expect: compiles
// Beside the wrong program: a unit is started by its transaction, whose header gives the start its wall and transaction, with
// the facts it states and the holdings the paths of that transaction gave it (design.md, section 5).
pub fn right<C: transaction::outcome::Cause>(
    by: &transaction::Transaction<C>,
    unit: base::id::Uuid,
    born: record::start::Born,
    facts: &[record::fact::Statement],
    holdings: &record::value::Holdings,
) -> Result<record::start::Started, record::refusal::Refusal> {
    let by = by.header();
    record::start::Start::begin(by.wall(), by.id(), unit, born, &mut record::line::Lines::begin(), facts, holdings)
}
