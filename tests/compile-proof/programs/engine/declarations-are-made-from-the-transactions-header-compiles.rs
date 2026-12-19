// expect: compiles
// Beside the wrong programs of audit P8: the declarations and ends of a transaction are made from its header, each through
// its checked call, which numbers the line.
use engine::declaration::end::Endable as _;

pub fn right(
    by: &transaction::Header<engine::cause::Cause, base::mark::Lent>,
    facts: (Vec<engine::declaration::fact::FactDeclarationRow<base::mark::Read>>, engine::declaration::fact::FactDeclaration),
    measures: (Vec<engine::declaration::measure::MeasureRow<base::mark::Read>>, base::id::Uuid),
    ending: &engine::declaration::end::Ending,
) -> Result<engine::declaration::Declarations, engine::declaration::refusal::FactRefusal> {
    let mut made = engine::declaration::Declarations::by(by);
    made.fact(facts.0.clone(), &std::collections::BTreeMap::new(), facts.1)?;
    made.measure(measures.0.clone(), &std::collections::BTreeMap::new(), measures.1)?;
    engine::declaration::fact::FactDeclarationRow::<base::mark::Read>::end(&mut made, ending, facts.0.first(), &std::collections::BTreeMap::new(), &[])?;
    engine::declaration::measure::MeasureRow::<base::mark::Read>::end(&mut made, ending, measures.0.first(), &std::collections::BTreeMap::new(), &[])?;
    Ok(made)
}
