// expect: E0308 mismatched types
// A start takes the `Statement`s its facts were parsed to and the `Holdings` its transaction's paths made: loose rows are neither.
pub fn wrong<C: transaction::outcome::Cause>(
    by: &transaction::Header<C>,
    id: base::id::Uuid,
    born: record::start::Born,
    holdings: &record::value::Holdings,
) -> Result<record::start::Started, record::refusal::Refusal> {
    record::start::Start::begin(by.wall(), by.id(), id, born, &mut record::line::Lines::begin(), &Vec::<record::fact::FactRow>::new(), holdings)
}
