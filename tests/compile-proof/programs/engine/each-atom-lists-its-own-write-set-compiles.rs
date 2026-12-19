// expect: compiles
// Each atom lists its own write set (audit A8, O15): the trigger, the node and an act give every row they write, as
// the inserts their units built, and the declarations give the rows they made, so the writer inserts lists and names no row
// kind; the grant rows and the record rows are given by the engine, so none here.
pub fn right(
    trigger: &trigger::Trigger,
    node: &node::Node<engine::declaration::fact::CheckedFact>,
    act: &action::act::Act<engine::cause::Cause, engine::declaration::fact::CheckedFact>,
    declared: &engine::declaration::Declarations,
) -> Result<usize, base::refusal::Refusal> {
    let (facts, measures, fact_ends, measure_ends) = declared.parts();
    Ok(store::trigger::rows(trigger)?.len() + store::node::rows(node)?.len() + facts.len() + measures.len() + fact_ends.len() + measure_ends.len()
        + store::action::act::rows(act, Vec::new(), Vec::new())?.len())
}
