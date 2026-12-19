// expect: compiles
// Beside the wrong program of audit S11: one `Terms` holds what stands of every kind, each kind's rule its own method.
pub fn right(
    wall: base::id::Uuid,
    facts: Vec<engine::declaration::fact::FactDeclarationRow<base::mark::Read>>,
    fact_ends: &std::collections::BTreeMap<engine::declaration::end::Ending, engine::declaration::fact::FactEndRow<base::mark::Read>>,
    measures: Vec<engine::declaration::measure::MeasureRow<base::mark::Read>>,
    measure_ends: &std::collections::BTreeMap<engine::declaration::end::Ending, engine::declaration::measure::MeasureEndRow<base::mark::Read>>,
    measure: base::id::Uuid,
) -> Result<(), engine::declaration::refusal::Refusal> {
    engine::declaration::Terms::of(wall, facts, fact_ends, measures, measure_ends)?.holds(measure)
}
