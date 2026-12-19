// expect: compiles
// Beside the wrong program of nets: the nets of a transaction are made from its paths, and holdings are made from the nets.
pub fn right<C: transaction::outcome::Cause>(
    transaction: &transaction::Transaction<C>,
    sides: &std::collections::BTreeMap<base::id::Uuid, record::value::Sides>,
    before: &std::collections::BTreeMap<(base::id::Uuid, base::id::Uuid), record::value::Holding>,
) -> Result<record::value::Holdings, transaction::refusal::Refusal> {
    let nets = transaction.nets()?;
    record::value::Holdings::of(&nets, sides, before, &mut record::line::Lines::begin()).map_err(transaction::refusal::Refusal::Record)
}
