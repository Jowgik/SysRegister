// expect: compiles
// Beside the wrong programs of audit O10: which declarations stand, and the select of their ends, are the declared row's own.
use engine::declaration::end::Endable as _;

pub fn right(
    wall: base::id::Uuid,
    declared: Vec<engine::declaration::measure::MeasureRow<base::mark::Read>>,
    ended: &std::collections::BTreeMap<engine::declaration::end::Ending, engine::declaration::measure::MeasureEndRow<base::mark::Read>>,
) -> Result<std::collections::BTreeMap<base::id::Uuid, engine::declaration::measure::MeasureRow<base::mark::Read>>, engine::declaration::refusal::Refusal> {
    engine::declaration::measure::MeasureRow::<base::mark::Read>::standing(wall, declared, ended)
}
